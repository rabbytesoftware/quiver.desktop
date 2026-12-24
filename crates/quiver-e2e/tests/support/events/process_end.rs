use std::io::Error;
use std::os::fd::{FromRawFd, OwnedFd, RawFd};

use tokio::io::unix::AsyncFd;
use tokio::io::Interest;

pub async fn end_of(pid: u32) {
    let handle = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
    if handle < 0 {
        let error = Error::last_os_error();
        let is_gone = error.raw_os_error() == Some(libc::ESRCH);
        assert!(is_gone, "watch process {pid}: {error}");
        return;
    }
    let handle = RawFd::try_from(handle).expect("a file descriptor");
    let handle = unsafe { OwnedFd::from_raw_fd(handle) };
    let process = unsafe { AsyncFd::register_with_interest(handle, Interest::READABLE) }
        .expect("wait on a process");
    drop(process.readable().await.expect("the end of a process"));
}
