use std::collections::HashMap;

use uuid::Uuid;
use webauthn_rs::prelude::*;

/// Global store for the app. Only one will be instantiated.
#[derive(Default)]
pub struct Store {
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
