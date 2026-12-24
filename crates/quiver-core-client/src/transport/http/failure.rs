use std::error::Error as _;
use std::io;
use std::iter::{once, successors};

use super::connection_mark::ConnectionMark;
use crate::Error;

pub(crate) fn failure(error: reqwest::Error) -> Error {
    let place = place_of_a_tls_failure(&error);
    let error = error.without_url();
    let below = causes(&error).map(ToString::to_string);
    let reason: Vec<String> = once(error.to_string()).chain(below).collect();
    let reason = reason.join(": ");
    if let Some((host, port)) = place {
        return Error::Tls { host, port, reason };
    }
    if error.is_connect() {
        return Error::Connect(reason);
    }
    Error::Protocol(reason)
}

pub(super) fn failure_before_an_answer(
    error: reqwest::Error,
    mark: &ConnectionMark,
) -> Error {
    let never_connected = error.is_timeout() && !mark.is_connected();
    match failure(error) {
        Error::Protocol(reason) if never_connected => Error::Connect(reason),
        other => other,
    }
}

fn causes(error: &reqwest::Error) -> impl Iterator<Item = &(dyn std::error::Error + 'static)> {
    successors(error.source(), |&error| error.source())
}

fn place_of_a_tls_failure(error: &reqwest::Error) -> Option<(String, u16)> {
    if !causes(error).any(is_of_tls) {
        return None;
    }
    let place = error.url()?;
    Some((place.host_str()?.to_owned(), place.port_or_known_default()?))
}

fn is_of_tls(error: &(dyn std::error::Error + 'static)) -> bool {
    let inside = error
        .downcast_ref::<io::Error>()
        .and_then(io::Error::get_ref);
    error.is::<native_tls::Error>() || inside.is_some_and(|inside| inside.is::<native_tls::Error>())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::testing::{ok, TwoWayCore};
    use crate::transport::http::test_authority::TestAuthority;

    async fn failure_at(address: &str) -> Error {
        failure(reqwest::get(address).await.unwrap_err())
    }

    #[tokio::test]
    async fn a_failed_handshake_is_told_from_a_failed_connection() {
        let _serialised = crate::SOCKET_TESTS.lock().await;
        let stranger = TwoWayCore::start(&TestAuthority::new(), |_| ok("{}")).await;
        let tls = failure_at(&stranger.address("https")).await;
        let wanted = stranger.port();
        assert!(
            matches!(&tls, Error::Tls { host, port, .. } if host == "127.0.0.1" && *port == wanted),
            "{tls:?}"
        );
        let nobody = failure_at("https://127.0.0.1:1").await;
        assert!(matches!(nobody, Error::Connect(_)), "{nobody:?}");
    }

    #[tokio::test]
    async fn a_failure_names_no_address() {
        let secret = "https://127.0.0.1:1/v0/ui/chat/?token=secret";
        let said = failure_at(secret).await.to_string();
        assert!(
            !said.contains("secret") && !said.contains("https://"),
            "{said}"
        );
    }
}
