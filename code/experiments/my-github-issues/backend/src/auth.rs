use url::Url;
use webauthn_rs::Webauthn;
use webauthn_rs::WebauthnBuilder;

/// Replying Party (RP).
pub mod rp {
    use crate::{ACTIVE_ENVIRONMENT, Environment};

    /// RP_ID. This must be a domain string.
    pub const ID: &str = match ACTIVE_ENVIRONMENT {
        Environment::Local => "localhost",
        _ => unimplemented!(),
    };

    /// RP_NAME.
    pub const NAME: &str = "Maguro";

    // RP_ORIGIN.
    pub const ORIGIN: &str = match ACTIVE_ENVIRONMENT {
        Environment::Local => "http://localhost:5173",
        _ => unimplemented!(),
    };
}

/// Create the Webauthn instance that is specific to this App.
pub fn webauthn_init() -> Webauthn {
    let rp_origin = Url::parse(rp::ORIGIN).expect("Invalid origin");
    let builder = WebauthnBuilder::new(rp::ID, &rp_origin)
        .expect("Invalid Webauthn config")
        .rp_name(rp::NAME);
    builder.build().expect("Failed to build Webauthn instance")
}
