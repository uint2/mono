// Diesel-related modules.
mod models;
mod schema;

mod store;

use models::Issue;
use store::Store;

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Html;
use axum::{Json, Router};
use diesel::associations::HasTable;
use diesel::prelude::*;
use diesel::{Connection, SqliteConnection};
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

async fn register_finish(
    State(state): State<AppState>,
    Json(req): Json<FinishRegisterRequest>,
) -> Result<Json<AuthStatus>, (StatusCode, String)> {
    let mut store = state.store.lock().unwrap();
    let registration_state = store
        .pending_reg
        .take()
        .ok_or((StatusCode::BAD_REQUEST, "No pending registration".to_string()))?;
    let passkey = state
        .webauthn
        .finish_passkey_registration(&req.credential, &registration_state)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    store.passkeys.push(passkey);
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

fn initial_state() -> AppState {
    let webauthn = Arc::new(get_webauthn_instance());
    let store = Arc::new(Mutex::new(Store {
        username: "alice".to_string(),
        ..Default::default()
    }));
    AppState { webauthn, store }
}

fn router() -> Router {
    use axum::routing::{get, post};

    Router::new()
        .route("/", get(index))
        .route("/register/start", post(register_start))
        .route("/register/finish", post(register_finish))
        .route("/login/start", post(login_start))
        .route("/login/finish", post(login_finish))
        .with_state(initial_state())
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

async fn async_main() {
    let app = router();

    let Ok(mut conn) = SqliteConnection::establish(DATABASE_URL) else {
        panic!("Error connecting to {}", DATABASE_URL);
    };
    use schema::issues::dsl::*;

    let x = issues::table().load::<Issue>(&mut conn);
    println!("{x:?}");
    // issues::table::load(&mut conn);

    // diesel::insert_into(issues)
    //     .values([
    //         &Issue::new(1, 1, "Live life", "Learn"),
    //         &Issue::new(2, 3, "Make mistakes", "Learn"),
    //     ])
    //     .execute(&mut conn)
    //     .unwrap();

    let addr = match ENVIRONMENT {
        Environment::Localhost => SocketAddr::from(([127, 0, 0, 1], 3000)),
        _ => unimplemented!(),
    };
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("Listening...");
    axum::serve(listener, app).await.unwrap();
}

fn main() {
    tokio_runtime().block_on(async_main());
}
