//! The OS process table and the version of the daemon holding the socket.

use std::process::Command;

use super::daemon::Daemon;

pub fn alive(pid: u32) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
}

pub fn pgrep(args: &[&str]) -> Vec<u32> {
    let found = Command::new("pgrep")
        .args(args)
        .output()
        .expect("run pgrep");
    String::from_utf8_lossy(&found.stdout)
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .collect()
}

/// `GET /versions`: the build of the process holding the socket right now, not of any file on disk.
pub async fn daemon_version(d: &Daemon) -> Option<String> {
    let reply = d.get("/versions").await.ok()?;
    reply.json()["version"].as_str().map(String::from)
}

pub fn kill(pid: u32) {
    let killed = Command::new("kill")
        .args(["-KILL", &pid.to_string()])
        .status();
    let is_over = killed.expect("run kill").success() || !alive(pid);
    assert!(is_over, "{pid} was not killed");
}
