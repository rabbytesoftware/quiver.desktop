use std::io::Error;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};

use tokio::io::unix::AsyncFd;
use tokio::io::Interest;

const LONGEST_MS: libc::c_int = 10_000;

pub async fn end_of(pid: u32) {
    let Some(process) = handle_of(pid) else {
        return;
    };
    let process = unsafe { AsyncFd::register_with_interest(process, Interest::READABLE) };
    let process = process.expect("wait on a process");
    drop(process.readable().await.expect("the end of a process"));
}

pub fn wait_for_end_of(pid: u32) {
    let Some(process) = handle_of(pid) else {
        return;
    };
    let mut wanted = libc::pollfd {
        fd: process.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    let ended = unsafe { libc::poll(&mut wanted, 1, LONGEST_MS) };
    if ended != 1 {
        eprintln!("process {pid} is still there");
    }
}

fn handle_of(pid: u32) -> Option<OwnedFd> {
    let handle = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
    if handle < 0 {
        let error = Error::last_os_error();
        let is_gone = error.raw_os_error() == Some(libc::ESRCH);
        assert!(is_gone, "watch process {pid}: {error}");
        return None;
    }
    let handle = RawFd::try_from(handle).expect("a file descriptor");
    Some(unsafe { OwnedFd::from_raw_fd(handle) })
}
