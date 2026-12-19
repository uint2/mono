use serde::{Deserialize, Deserializer, Serialize, Serializer};
use webauthn_rs::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    /// Username. Also used as document ID in firestore.
    username: String,
    /// Passkey.
    #[serde(default)]
    passkeys: Vec<FlatPasskey>,
}

#[derive(Debug, Clone)]
struct FlatPasskey(Passkey);

impl<'de> Deserialize<'de> for FlatPasskey {
    fn deserialize<D>(deserializer: D) -> Result<FlatPasskey, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = <&'de str>::deserialize(deserializer)?;
        serde_json::from_str(value)
            .map_err(|err| serde::de::Error::custom(format!("Serde JSON Error: {err:?}")))
    }
}

impl Serialize for FlatPasskey {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let value = serde_json::to_string(&self).map_err(|err| {
            serde::ser::Error::custom(format!("Serde JSON Error: {err:?}"))
        })?;
        value.serialize(serializer)
    }
}

impl User {
    pub const fn new(username: String) -> Self {
        Self { username, passkeys: Vec::new() }
    }

    pub fn add_passkey(&mut self, passkey: Passkey) {
        self.passkeys.push(FlatPasskey(passkey));
    }

    pub fn passkeys(&self) -> Vec<Passkey> {
        self.passkeys.iter().map(|v| v.0.clone()).collect()
    }
}
