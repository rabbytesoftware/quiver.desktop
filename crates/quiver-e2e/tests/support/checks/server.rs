use serde_json::Value;
use tokio::net::TcpStream;

use super::printed::until_printed;
use crate::support::daemon::Daemon;
use crate::support::lifecycle::runtime_of;

const SERVES: &str = "Serving HTTP";

pub async fn port_of(
    core: &Daemon,
    identity: &str,
    name: &str,
) -> u16 {
    let run = runtime_of(core, identity).await["active_run"].clone();
    let port = run["variables"][name].as_str().map(str::parse);
    match port {
        Some(Ok(port)) => port,
        _ => panic!("{identity} has no {name}: {run}"),
    }
}

pub async fn is_listening(port: u16) -> bool {
    TcpStream::connect(("127.0.0.1", port)).await.is_ok()
}

pub async fn assert_answers(
    core: &Daemon,
    identity: &str,
    name: &str,
) -> u16 {
    until_printed(core, identity, SERVES).await;
    let port = port_of(core, identity, name).await;
    let reply = Daemon::tcp(port).get("/").await.expect("an answer");
    assert_eq!(reply.status, 200, "{identity} on {port}");
    port
}

pub async fn state_of(
    core: &Daemon,
    identity: &str,
) -> Value {
    runtime_of(core, identity).await["state"].clone()
}
