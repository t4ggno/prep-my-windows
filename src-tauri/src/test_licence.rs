use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::{Signer, SigningKey};
use pureportal_billing::catalog::{self, Channel};
use pureportal_billing::{
    CredentialStore, Environment, FileCredentialStore, HubClient, LicenceClient,
    LicenceClientConfig, PublicLicenceKey, StoredLicence,
};
use serde_json::json;

use crate::plan::{SLUG, hub_url};

pub const NOW: i64 = 1_800_000_000;
const KID: &str = "test-prep-my-windows";

fn signing_key() -> SigningKey {
    SigningKey::from_bytes(&[13; 32])
}

pub fn token(entitlements: &[&str], exp: i64) -> String {
    let header = json!({ "alg": "EdDSA", "typ": "pp-licence+jwt", "kid": KID });
    let claims = json!({
        "iss": hub_url(),
        "aud": SLUG,
        "sub": "hld_test",
        "plan": "plus",
        "ent": entitlements,
        "lim": {},
        "src": "purchase",
        "ch": "web",
        "paid_through": null,
        "iat": exp - 86_400,
        "nbf": exp - 86_400,
        "exp": exp,
        "jti": "lt_test",
    });
    let signed = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(header.to_string()),
        URL_SAFE_NO_PAD.encode(claims.to_string())
    );
    let signature = signing_key().sign(signed.as_bytes());
    format!("{signed}.{}", URL_SAFE_NO_PAD.encode(signature.to_bytes()))
}

pub fn client(directory: &Path, token: Option<String>) -> LicenceClient {
    let store = Arc::new(FileCredentialStore::in_data_dir(directory));
    if token.is_some() {
        store
            .save(&StoredLicence {
                holder_id: "hld_test".into(),
                credential: "credential".into(),
                token,
            })
            .unwrap();
    }
    let mut config = LicenceClientConfig::new(
        catalog::app(SLUG).unwrap(),
        "Test PC",
        Channel::Web,
        Environment::Test,
        store,
    )
    .unwrap();
    config.hub = HubClient::new(hub_url()).unwrap();
    config.keys = vec![PublicLicenceKey {
        kty: "OKP".into(),
        crv: "Ed25519".into(),
        kid: KID.into(),
        x: URL_SAFE_NO_PAD.encode(signing_key().verifying_key().to_bytes()),
    }];
    config.clock = Arc::new(|| NOW);
    LicenceClient::new(config).unwrap()
}

pub fn directory(name: &str) -> PathBuf {
    let directory =
        std::env::temp_dir().join(format!("prep-my-windows-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    directory
}
