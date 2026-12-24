use super::*;
use crate::transport::http::HttpTransport;
use std::time::Duration;
use tokio::net::TcpListener;

#[test]
fn close_sentinel_without_a_close_frame_is_the_bare_sentinel() {
    assert_eq!(close_sentinel(None), WS_CLOSE_SENTINEL);
}

#[test]
fn close_sentinel_carries_the_daemons_code_and_reason() {
    let info = (1000_u16, "completed".to_string());
    assert_eq!(
        close_sentinel(Some(&info)),
        format!("{WS_CLOSE_SENTINEL}\u{0}1000\u{0}completed")
    );
}

/// A transport pointed at a live loopback listener. TCP rather than a unix
/// socket so these tests run identically on every platform: the bridge only
/// ever sees the `WsStream` a transport hands back, so which kind of socket
/// carries it is not what is under test here.
async fn listening() -> (TcpListener, HttpTransport) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    (listener, HttpTransport::new(format!("http://{addr}"), None))
}

struct ClosureSink<F>(F);

impl<F: Fn(String) + Send + Sync + 'static> FrameSink for ClosureSink<F> {
    fn send(
        &self,
        frame: String,
    ) {
        (self.0)(frame)
    }
}

/// A sink that fires `tx` when the close sentinel arrives, so a test can block on
/// the connection actually being torn down rather than on a clock.
fn sentinel_sink(tx: oneshot::Sender<()>) -> impl FrameSink {
    let tx = Mutex::new(Some(tx));
    ClosureSink(move |frame: String| {
        if frame == WS_CLOSE_SENTINEL {
            if let Some(tx) = tx.lock().unwrap().take() {
                let _ = tx.send(());
            }
        }
    })
}

fn silent_sink() -> impl FrameSink {
    ClosureSink(|_| {})
}

/// Records every frame it is handed, so a test can assert on what did NOT
/// reach the shim as well as on what did.
fn recording_sink(seen: &Arc<Mutex<Vec<String>>>) -> impl FrameSink {
    let seen = Arc::clone(seen);
    ClosureSink(move |frame: String| seen.lock().unwrap().push(frame))
}

/// The daemon closing a stream on its own initiative — what it does on every
/// watcher release and workspace switch.
async fn accept_then_close(listener: &TcpListener) {
    if let Ok((stream, _)) = listener.accept().await {
        if let Ok(ws) = tokio_tungstenite::accept_async(stream).await {
            drop(ws);
        }
    }
}

/// A wedged daemon: it completes the upgrade and then never touches the socket again
/// — never reads it, never answers, never closes it.
///
/// Getting this peer right is the whole point of the two tests below. Retiring a
/// connection ends the writer, which half-closes our socket (`SHUT_WR`) — and a
/// *healthy* daemon reacts to that EOF by closing its end, which wakes our reader all
/// by itself. So a fake daemon that reads its socket cannot tell a working teardown
/// from a broken one: both look identical. This one never reads, so nothing but our
/// own cancellation can free the descriptor, which is precisely the case cancellation
/// exists for — and the case a wedged daemon actually presents.
fn spawn_wedged_daemon(listener: TcpListener) {
    tokio::spawn(async move {
        if let Ok((stream, _)) = listener.accept().await {
            if let Ok(_ws) = tokio_tungstenite::accept_async(stream).await {
                // Hold the connection open forever, without ever polling it.
                std::future::pending::<()>().await;
            }
        }
    });
}

#[cfg(unix)]
mod descriptors;
mod frames;
mod lifetime;
