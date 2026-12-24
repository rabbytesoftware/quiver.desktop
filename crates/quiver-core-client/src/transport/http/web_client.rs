use reqwest::ClientBuilder;

#[cfg(not(test))]
pub(crate) fn web_client() -> ClientBuilder {
    reqwest::Client::builder()
}

#[cfg(test)]
pub(crate) fn web_client() -> ClientBuilder {
    let known = super::test_authority::KNOWN.certificate();
    reqwest::Client::builder().add_root_certificate(known)
}
