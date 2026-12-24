use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;
use tokio_rustls::TlsAcceptor;

use super::Seen;
use crate::transport::http::test_authority::TestAuthority;
use crate::transport::testing::drain_request;

const FIRST_BYTE_OF_TLS: u8 = 0x16;

pub(crate) struct TwoWayCore {
    place: SocketAddr,
    seen: Arc<Mutex<Vec<Seen>>>,
    serving: JoinHandle<()>,
}

impl TwoWayCore {
    pub async fn start(
        authority: &TestAuthority,
        answer: impl Fn(&Seen) -> String + Send + Sync + 'static,
    ) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let place = listener.local_addr().unwrap();
        let seen = Arc::<Mutex<Vec<Seen>>>::default();
        let tls = TlsAcceptor::from(authority.server_here());
        let heard = seen.clone();
        let serving = tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                serve(socket, &tls, &heard, &answer).await;
            }
        });
        Self {
            place,
            seen,
            serving,
        }
    }

    pub fn address(
        &self,
        scheme: &str,
    ) -> String {
        format!("{scheme}://{}", self.place)
    }

    pub fn port(&self) -> u16 {
        self.place.port()
    }

    pub fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }
}

impl Drop for TwoWayCore {
    fn drop(&mut self) {
        self.serving.abort();
    }
}

async fn serve(
    socket: TcpStream,
    tls: &TlsAcceptor,
    heard: &Mutex<Vec<Seen>>,
    answer: &impl Fn(&Seen) -> String,
) {
    let mut first = [0];
    if socket.peek(&mut first).await.is_err() {
        return;
    }
    if first != [FIRST_BYTE_OF_TLS] {
        return talk(socket, "http", heard, answer).await;
    }
    if let Ok(socket) = tls.accept(socket).await {
        talk(socket, "https", heard, answer).await;
    }
}

async fn talk(
    mut socket: impl AsyncRead + AsyncWrite + Unpin,
    scheme: &'static str,
    heard: &Mutex<Vec<Seen>>,
    answer: &impl Fn(&Seen) -> String,
) {
    let text = String::from_utf8(drain_request(&mut socket).await).unwrap();
    if text.is_empty() {
        return;
    }
    let seen = Seen { scheme, text };
    let reply = answer(&seen);
    heard.lock().unwrap().push(seen);
    socket.write_all(reply.as_bytes()).await.ok();
    socket.shutdown().await.ok();
}
