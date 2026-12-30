use std::ffi::CString;
use std::io::{Error, ErrorKind, Read};
use std::os::fd::FromRawFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use tokio::io::unix::AsyncFd;

const QUEUE: usize = 64 * 1024;
const CHANGES: u32 = libc::IN_CREATE
    | libc::IN_DELETE
    | libc::IN_MODIFY
    | libc::IN_ATTRIB
    | libc::IN_MOVED_FROM
    | libc::IN_MOVED_TO;

pub struct FolderEvents {
    queue: AsyncFd<std::fs::File>,
    folders: Vec<PathBuf>,
}

impl FolderEvents {
    pub fn of(folders: Vec<PathBuf>) -> Self {
        let queue = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
        assert!(queue >= 0, "inotify: {}", Error::last_os_error());
        let queue = unsafe { std::fs::File::from_raw_fd(queue) };
        Self {
            queue: unsafe { AsyncFd::register(queue) }.expect("wait on the file system"),
            folders,
        }
    }

    pub fn watch_what_is_there(&self) {
        for folder in &self.folders {
            self.watch(folder);
        }
    }

    fn watch(
        &self,
        folder: &Path,
    ) {
        use std::os::fd::AsRawFd;

        let path = CString::new(folder.as_os_str().as_bytes()).expect("a path");
        let queue = self.queue.get_ref().as_raw_fd();
        let watched = unsafe { libc::inotify_add_watch(queue, path.as_ptr(), CHANGES) };
        let error = Error::last_os_error();
        let is_missing = error.kind() == ErrorKind::NotFound;
        assert!(watched >= 0 || is_missing, "watch {folder:?}: {error}");
    }

    pub async fn next(&self) {
        let mut events = vec![0; QUEUE];
        loop {
            let mut ready = self.queue.readable().await.expect("the file system");
            if let Ok(read) = ready.try_io(|queue| queue.get_ref().read(&mut events)) {
                read.expect("read what changed");
                return;
            }
        }
    }
}
