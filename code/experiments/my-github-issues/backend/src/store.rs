use crate::auth;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use firestore::{FirestoreDb, FirestoreExprBuilder};
use uuid::Uuid;
use webauthn_rs::prelude::*;

/// Global state of the App.
#[derive(Clone)]
pub struct AppState {
    /// (external) Webauthn library state.
    webauthn: Arc<Webauthn>,
    /// (external) Google Firestore.
    gfs: FirestoreDb,
    /// Stores data specific to this app.
    store: Arc<Mutex<MaguroStore>>,
}

impl AppState {
    pub fn new(gfs: FirestoreDb) -> Self {
        let webauthn = Arc::new(auth::webauthn_init());
        let store = Arc::new(Mutex::new(MaguroStore {
            username: "alice".to_string(),
            ..Default::default()
        }));
        AppState { webauthn, store, gfs }
    }
    pub fn local<'a>(&'a self) -> MutexGuard<'a, MaguroStore> {
        self.store.lock().unwrap()
    }

    pub fn webauthn(&self) -> &Webauthn {
        self.webauthn.as_ref()
    }

    pub fn fluent<'a>(&'a self) -> FirestoreExprBuilder<'a, FirestoreDb> {
        self.gfs.fluent()
    }
}

/// Global store for the app. Only one will be instantiated.
#[derive(Default)]
pub struct MaguroStore {
    pub user_id: Option<Uuid>,
    pub username: String,
    pub passkeys: Vec<Passkey>,
    /// Pending registration state.
    pub pending_reg: Option<PasskeyRegistration>,
    /// Pending authentication state.
    pub pending_auth: Option<PasskeyAuthentication>,
    // Track sign counts if you persist passkeys to a real DB
    pub counters: HashMap<Vec<u8>, u32>,
}
