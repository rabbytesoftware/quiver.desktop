use native_tls::{TlsConnector, TlsConnectorBuilder};
use reqwest::ClientBuilder;

#[cfg(not(test))]
pub(crate) fn web_client() -> ClientBuilder {
    reqwest::Client::builder()
}

#[cfg(test)]
pub(crate) fn web_client() -> ClientBuilder {
    let known = reqwest::Certificate::from_der(super::test_authority::KNOWN.der()).unwrap();
    reqwest::Client::builder().add_root_certificate(known)
}

#[cfg(not(test))]
pub(super) fn tls_connector() -> TlsConnectorBuilder {
    TlsConnector::builder()
}

#[cfg(test)]
pub(super) fn tls_connector() -> TlsConnectorBuilder {
    let known = native_tls::Certificate::from_der(super::test_authority::KNOWN.der()).unwrap();
    let mut connector = TlsConnector::builder();
    connector.add_root_certificate(known);
    connector
}
