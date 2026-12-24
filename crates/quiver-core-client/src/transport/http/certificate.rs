use std::time::Duration;

use native_tls::{TlsConnector, TlsConnectorBuilder};
use tokio::net::TcpStream;
use tokio::time::timeout;

use super::web_client::tls_connector;
use crate::Error;

const ONE_HANDSHAKE: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Handshake {
    Done,
    Refused,
    Unreached,
}

pub(crate) async fn named(error: Error) -> Error {
    let of_tls = match &error {
        Error::OnlyOverHttps { reason, .. } => reason.as_ref(),
        _ => &error,
    };
    let Error::Tls { host, port, .. } = of_tls else {
        return error;
    };
    if !is_the_certificate(host, *port).await {
        return error;
    }
    Error::Certificate { host: host.clone() }
}

async fn is_the_certificate(
    host: &str,
    port: u16,
) -> bool {
    let checked = tls_connector();
    let mut unchecked = tls_connector();
    unchecked
        .danger_accept_invalid_certs(true)
        .danger_accept_invalid_hostnames(true);
    handshake(host, port, &checked).await == Handshake::Refused
        && handshake(host, port, &unchecked).await == Handshake::Done
}

async fn handshake(
    host: &str,
    port: u16,
    connector: &TlsConnectorBuilder,
) -> Handshake {
    let Ok(connector) = connector.build() else {
        return Handshake::Unreached;
    };
    timeout(ONE_HANDSHAKE, shake_hands(host, port, connector))
        .await
        .unwrap_or(Handshake::Unreached)
}

async fn shake_hands(
    host: &str,
    port: u16,
    connector: TlsConnector,
) -> Handshake {
    let host = host.trim_matches(['[', ']']);
    let Ok(socket) = TcpStream::connect((host, port)).await else {
        return Handshake::Unreached;
    };
    let connector = tokio_native_tls::TlsConnector::from(connector);
    match connector.connect(host, socket).await {
        Ok(_) => Handshake::Done,
        Err(_) => Handshake::Refused,
    }
}

#[cfg(test)]
mod tests {
    use tokio::net::TcpListener;

    use super::*;
    use crate::remote::testing::{ok, TwoWayCore};
    use crate::transport::http::test_authority::{TestAuthority, KNOWN};

    fn failed_at(port: u16) -> Error {
        Error::Tls {
            host: "127.0.0.1".into(),
            port,
            reason: "it failed once".into(),
        }
    }

    fn after_a_redirect(reason: Error) -> Error {
        Error::OnlyOverHttps {
            host: "127.0.0.1".into(),
            reason: Box::new(reason),
        }
    }

    #[tokio::test]
    async fn a_certificate_nobody_vouches_for_is_named() {
        let _serialised = crate::SOCKET_TESTS.lock().await;
        let stranger = TwoWayCore::start(&TestAuthority::new(), |_| ok("{}")).await;
        let failed = failed_at(stranger.port());
        for error in [failed.clone(), after_a_redirect(failed)] {
            let error = named(error).await;
            assert!(
                matches!(&error, Error::Certificate { host } if host == "127.0.0.1"),
                "{error:?}"
            );
        }
        assert!(stranger.seen().is_empty());
    }

    #[tokio::test]
    async fn a_handshake_that_failed_for_another_reason_is_not_the_certificate() {
        let _serialised = crate::SOCKET_TESTS.lock().await;
        let known = TwoWayCore::start(&KNOWN, |_| ok("{}")).await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let hangs_up = listener.local_addr().unwrap().port();
        let hanging_up = tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                drop(socket);
            }
        });
        for port in [known.port(), hangs_up] {
            let error = named(failed_at(port)).await;
            assert!(matches!(error, Error::Tls { .. }), "{error:?}");
            let error = named(after_a_redirect(failed_at(port))).await;
            assert!(matches!(error, Error::OnlyOverHttps { .. }), "{error:?}");
        }
        hanging_up.abort();
    }
}
