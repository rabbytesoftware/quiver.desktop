use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;
use tokio_rustls::TlsAcceptor;

use crate::transport::http::test_authority::TestAuthority;
use crate::transport::testing::drain_request;

const FIRST_BYTE_OF_TLS: u8 = 0x16;

#[derive(Clone, Debug)]
pub(crate) struct Seen {
    pub scheme: &'static str,
    pub text: String,
}

impl Seen {
    pub fn path(&self) -> &str {
        self.text.split(' ').nth(1).unwrap()
    }

    pub fn host(&self) -> &str {
        let mut lines = self.text.lines().filter_map(|line| line.split_once(": "));
        let host = lines.find(|(name, _)| name.eq_ignore_ascii_case("host"));
        host.unwrap().1
    }

    pub fn has(
        &self,
        text: &str,
    ) -> bool {
        self.text.to_lowercase().contains(text)
    }
}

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

    pub fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }
}

impl Drop for TwoWayCore {
    fn drop(&mut self) {
        self.serving.abort();
    }
}

pub(crate) fn ok(body: &str) -> String {
    let length = body.len();
    format!("HTTP/1.1 200 OK\r\ncontent-length: {length}\r\nconnection: close\r\n\r\n{body}")
}

pub(crate) fn redirect(
    status: u16,
    to: &str,
) -> String {
    format!("HTTP/1.1 {status} Moved\r\nlocation: {to}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
}

pub(crate) fn moved_to_https(
    status: u16,
    seen: &Seen,
) -> String {
    redirect(status, &format!("https://{}{}", seen.host(), seen.path()))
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
