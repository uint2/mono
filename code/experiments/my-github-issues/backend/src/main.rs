// Diesel-related modules.
// mod models;
// mod schema;

mod store;

use serde_json::Value;
// use models::Issue;
use store::Store;

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Html;
use axum::{Json, Router};
use firestore::{FirestoreDb, FirestoreDbOptions};
use serde::{Deserialize, Serialize};
use url::Url;
use uuid::Uuid;
use webauthn_rs::prelude::*;

fn tokio_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_time()
        .enable_io()
        .worker_threads(8)
        .build()
        .unwrap()
}

enum Environment {
    Localhost,
    Remote,
}

const ENVIRONMENT: Environment = Environment::Localhost;

const RP_ID: &str = match ENVIRONMENT {
    Environment::Localhost => "localhost",
    _ => unimplemented!(),
};

const DATABASE_URL: &str = "store.sqlite";

/// Global state of the App.
#[derive(Clone)]
struct AppState {
    webauthn: Arc<Webauthn>,
    /// Google Firestore
    gfs: FirestoreDb,
    store: Arc<Mutex<Store>>,
}

async fn index() -> Html<&'static str> {
    println!("GOT HERE");
    Html(
        r#"<!doctype html>
<html>
    <head>
        <meta charset="utf-8" />
        <title>WebAuthn Hello World</title>
    </head>
    <body>
        <p>helloworld</p>
    </body>
</html>"#,
    )
}

#[derive(Deserialize)]
struct StartRegisterRequest {
    username: String,
}

#[derive(Deserialize)]
struct FinishRegisterRequest {
    username: String,
    credential: RegisterPublicKeyCredential,
}

#[derive(Serialize)]
struct AuthStatus {
    ok: bool,
    message: String,
}

async fn register_start(
    State(state): State<AppState>,
    Json(req): Json<StartRegisterRequest>,
) -> Result<Json<CreationChallengeResponse>, (StatusCode, String)> {
    let mut store = state.store.lock().unwrap();
    let uid = store.user_id.unwrap_or_else(Uuid::new_v4);
    store.user_id = Some(uid);
    store.username = req.username.clone();

    let exclude_credentials: Vec<_> =
        store.passkeys.iter().map(|pk| pk.cred_id().clone()).collect();

    let (creation_challenge_response, reg_state) = state
        .webauthn
        .start_passkey_registration(
            uid,
            &req.username,
            &req.username,
            Some(exclude_credentials),
        )
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    store.pending_reg = Some(reg_state);

    Ok(Json(creation_challenge_response))
}

#[axum::debug_handler]
async fn register_finish(
    State(state): State<AppState>,
    Json(req): Json<FinishRegisterRequest>,
) -> Result<Json<AuthStatus>, (StatusCode, String)> {
    let username: String;
    let serialized_passkey: String;
    {
        let mut store = state.store.lock().unwrap();
        let registration_state = store
            .pending_reg
            .take()
            .ok_or((StatusCode::BAD_REQUEST, "No pending registration".to_string()))?;
        let passkey = state
            .webauthn
            .finish_passkey_registration(&req.credential, &registration_state)
            .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
        username = store.username.clone();
        serialized_passkey = serde_json::to_string(&passkey).unwrap();
        store.passkeys.push(passkey);
    }

    let user = User { firestore_id: "".into(), name: username, serialized_passkey };

    state
        .gfs
        .fluent()
        .insert()
        .into("users")
        .generate_document_id()
        .object(&user)
        .execute::<User>()
        .await
        .unwrap();

    Ok(Json(AuthStatus { ok: true, message: "Passkey registered!".to_string() }))
}

async fn login_start(
    State(state): State<AppState>,
) -> Result<Json<RequestChallengeResponse>, (StatusCode, String)> {
    let mut store = state.store.lock().unwrap();
    if store.passkeys.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Register a passkey first".to_string()));
    }

    let (request_challenge_response, auth_state) = state
        .webauthn
        .start_passkey_authentication(&store.passkeys)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    store.pending_auth = Some(auth_state);
    Ok(Json(request_challenge_response))
}

async fn login_finish(
    State(state): State<AppState>,
    Json(auth): Json<PublicKeyCredential>,
) -> Result<Json<AuthStatus>, (StatusCode, String)> {
    let mut store = state.store.lock().unwrap();
    let auth_state = store
        .pending_auth
        .take()
        .ok_or((StatusCode::BAD_REQUEST, "No pending authentication".to_string()))?;
    let auth_result = state
        .webauthn
        .finish_passkey_authentication(&auth, &auth_state)
        .map_err(|e| (StatusCode::UNAUTHORIZED, e.to_string()))?;

    // In production, update stored credential counter from 'auth result'.
    let _ = &auth_result;

    Ok(Json(AuthStatus {
        ok: true,
        message: format!("Authenticated as {}", store.username),
    }))
}

fn initial_state(gfs: FirestoreDb) -> AppState {
    let webauthn = Arc::new(get_webauthn_instance());
    let store = Arc::new(Mutex::new(Store {
        username: "alice".to_string(),
        ..Default::default()
    }));
    AppState { webauthn, store, gfs }
}

fn router(gfs: FirestoreDb) -> Router {
    use axum::routing::{get, post};

    Router::new()
        .route("/", get(index))
        .route("/register/start", post(register_start))
        .route("/register/finish", post(register_finish))
        .route("/login/start", post(login_start))
        .route("/login/finish", post(login_finish))
        .with_state(initial_state(gfs))
}

fn get_webauthn_instance() -> Webauthn {
    let rp_origin = match ENVIRONMENT {
        Environment::Localhost => "http://localhost:5173",
        _ => unimplemented!(),
    };
    let rp_origin = Url::parse(rp_origin).expect("Invalid origin");
    let builder = WebauthnBuilder::new(RP_ID, &rp_origin)
        .expect("Invalid WebAuthn config")
        .rp_name("Khang's GitHub Issues");
    builder.build().expect("Failed to build WebAuthn instance")
}

async fn init_firestore_db() -> FirestoreDb {
    const PROJECT_ID: &str = "fleet-symbol-505423-n5";
    const DATABASE_ID: &str = "maguro-database";
    let opts = FirestoreDbOptions::new(PROJECT_ID.to_string())
        .with_database_id(DATABASE_ID.to_string());
    // Obtain this JSON key file from the Google Cloud Console "IAM & Admin",
    // then "Service Accounts".
    let secrets = "google-cloud-secrets.json".into();
    FirestoreDb::with_options_service_account_key_file(opts, secrets).await.unwrap()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct User {
    /// Automatically-generated firestore ID.
    #[serde(skip_deserializing, skip_serializing)]
    firestore_id: String,
    /// Username.
    name: String,
    /// Passkey.
    serialized_passkey: String,
}

impl User {
    pub fn passkey(&self) -> Option<Passkey> {
        serde_json::from_str(&self.serialized_passkey).ok()
    }
}

async fn async_main(port: Option<u16>) {
    let gfs = init_firestore_db().await;
    println!("{gfs:?}");
    println!("{}", gfs.get_documents_path());

    let raw_doc = gfs
        .fluent()
        .select()
        .from("users")
        .filter(|q| q.field("name").eq("root"))
        .query()
        .await
        .unwrap();
    println!("{raw_doc:?}");
    for x in raw_doc {
        let mut user = firestore::firestore_document_to_serializable::<User>(&x).unwrap();
        user.firestore_id = x.name;
        x.fields;
    }

    let user = gfs
        .fluent()
        .select()
        .from("users")
        .filter(|q| q.field("name").eq("root"))
        .obj::<User>()
        .query()
        .await
        .unwrap();
    println!("{user:?}");

    let app = router(gfs);

    let addr = match ENVIRONMENT {
        Environment::Localhost => SocketAddr::from(([0, 0, 0, 0], port.unwrap_or(3000))),
        _ => unimplemented!(),
    };
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("Listening...");
    axum::serve(listener, app).await.unwrap();
}

fn main() {
    let argv: Vec<_> = std::env::args().collect();
    let argv1 = argv.get(1).and_then(|v| v.parse::<u16>().ok());
    tokio_runtime().block_on(async_main(argv1));
}
