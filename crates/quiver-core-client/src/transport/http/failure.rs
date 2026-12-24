use std::error::Error as _;
use std::io;
use std::iter::successors;
use std::time::Duration;

use native_tls::TlsConnector;
use tokio::net::TcpStream;
use tokio::time::timeout;

use crate::Error;

const SECOND_LOOK: Duration = Duration::from_secs(10);

pub(crate) async fn failure(error: reqwest::Error) -> Error {
    if let Some(host) = host_with_a_bad_certificate(&error).await {
        return Error::Certificate { host };
    }
    let below = causes(&error).map(ToString::to_string);
    let reason: Vec<String> = std::iter::once(error.to_string()).chain(below).collect();
    let reason = reason.join(": ");
    if error.is_connect() {
        return Error::Connect(reason);
    }
    Error::Protocol(reason)
}

fn causes(error: &reqwest::Error) -> impl Iterator<Item = &(dyn std::error::Error + 'static)> {
    successors(error.source(), |&error| error.source())
}

async fn host_with_a_bad_certificate(error: &reqwest::Error) -> Option<String> {
    if !causes(error).any(is_of_tls) {
        return None;
    }
    let place = error.url()?;
    let (host, port) = (place.host_str()?, place.port_or_known_default()?);
    let looked = timeout(SECOND_LOOK, speaks_tls_unchecked(host, port)).await;
    looked.ok()??;
    Some(host.to_owned())
}

fn is_of_tls(error: &(dyn std::error::Error + 'static)) -> bool {
    let inside = error
        .downcast_ref::<io::Error>()
        .and_then(io::Error::get_ref);
    error.is::<native_tls::Error>() || inside.is_some_and(|inside| inside.is::<native_tls::Error>())
}

async fn speaks_tls_unchecked(
    host: &str,
    port: u16,
) -> Option<()> {
    let unchecked = TlsConnector::builder()
        .danger_accept_invalid_certs(true)
        .danger_accept_invalid_hostnames(true)
        .build()
        .ok()?;
    let address = host.trim_matches(['[', ']']);
    let socket = TcpStream::connect((address, port)).await.ok()?;
    let spoken = tokio_native_tls::TlsConnector::from(unchecked)
        .connect(address, socket)
        .await;
    spoken.is_ok().then_some(())
}

#[cfg(test)]
mod tests {
    use tokio::net::TcpListener;

    use super::*;
    use crate::remote::two_way_core::{ok, TwoWayCore};
    use crate::transport::http::test_authority::TestAuthority;

    async fn failure_at(address: String) -> Error {
        let answer = reqwest::get(address).await;
        failure(answer.unwrap_err()).await
    }

    #[tokio::test]
    async fn only_a_certificate_that_does_not_hold_is_named() {
        let _serialised = crate::FD_TESTS.lock().await;
        let stranger = TwoWayCore::start(&TestAuthority::new(), |_| ok("{}")).await;
        let named = failure_at(stranger.address("https")).await;
        assert!(matches!(named, Error::Certificate { host } if host == "127.0.0.1"));
        assert!(stranger.seen().is_empty());

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let place = format!("https://{}", listener.local_addr().unwrap());
        let hangs_up = tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                drop(socket);
            }
        });
        let other = failure_at(place).await;
        hangs_up.abort();
        assert!(matches!(other, Error::Connect(_)), "{other:?}");

        let nobody = failure_at("https://127.0.0.1:1".to_owned()).await;
        assert!(matches!(nobody, Error::Connect(_)), "{nobody:?}");
    }
}
