use std::sync::{Arc, LazyLock};
use std::time::{Duration, SystemTime};

use rcgen::{
    BasicConstraints, Certificate, CertificateParams, ExtendedKeyUsagePurpose, IsCa, KeyPair,
};
use tokio_rustls::rustls::crypto::ring::default_provider;
use tokio_rustls::rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio_rustls::rustls::ServerConfig;

const HERE: &str = "127.0.0.1";
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

pub(crate) static KNOWN: LazyLock<TestAuthority> = LazyLock::new(TestAuthority::new);

pub(crate) struct TestAuthority {
    certificate: Certificate,
    key: KeyPair,
}

impl TestAuthority {
    pub fn new() -> Self {
        let mut wanted = lasting_two_days(Vec::new());
        wanted.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let key = KeyPair::generate().unwrap();
        let certificate = wanted.self_signed(&key).unwrap();
        Self { certificate, key }
    }

    pub fn certificate(&self) -> reqwest::Certificate {
        reqwest::Certificate::from_der(self.certificate.der()).unwrap()
    }

    pub fn server_here(&self) -> Arc<ServerConfig> {
        let mut wanted = lasting_two_days(vec![HERE.to_owned()]);
        wanted.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        let key = KeyPair::generate().unwrap();
        let certificate = wanted
            .signed_by(&key, &self.certificate, &self.key)
            .unwrap();
        let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der()));
        let config = ServerConfig::builder_with_provider(Arc::new(default_provider()))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![certificate.der().clone()], key)
            .unwrap();
        Arc::new(config)
    }
}

fn lasting_two_days(names: Vec<String>) -> CertificateParams {
    let now = SystemTime::now();
    let mut wanted = CertificateParams::new(names).unwrap();
    wanted.not_before = (now - DAY).into();
    wanted.not_after = (now + DAY).into();
    wanted
}
