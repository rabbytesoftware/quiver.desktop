use std::io::{Error, ErrorKind, Result};
use std::os::fd::RawFd;

const FOR_EVER: i32 = -1;

pub(super) fn wait_for_news<const FILES: usize>(files: [RawFd; FILES]) -> Result<[bool; FILES]> {
    let mut asked = files.map(|fd| libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    });
    loop {
        let answered = unsafe { libc::poll(asked.as_mut_ptr(), FILES as libc::nfds_t, FOR_EVER) };
        if answered >= 0 {
            return Ok(asked.map(|file| file.revents != 0));
        }
        let error = Error::last_os_error();
        if error.kind() != ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;
    use std::os::fd::AsRawFd as _;
    use std::os::unix::net::UnixStream;

    use super::*;

    #[test]
    fn what_was_written_and_what_was_closed_is_news_and_a_missing_file_is_none() {
        let (mut writes, written) = UnixStream::pair().unwrap();
        let (_silent, quiet) = UnixStream::pair().unwrap();
        let (closes, closed) = UnixStream::pair().unwrap();
        writes.write_all(b"news").unwrap();
        drop(closes);
        let files = [
            written.as_raw_fd(),
            quiet.as_raw_fd(),
            closed.as_raw_fd(),
            -1,
        ];
        let news = wait_for_news(files).unwrap();
        assert_eq!(news, [true, false, true, false]);
    }
}
