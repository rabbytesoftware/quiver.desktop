use std::fs::File;
use std::io::{Error, Read, Result};
use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd};
use std::{mem, ptr};

const EXPIRATIONS: usize = mem::size_of::<u64>();

pub(super) fn jump_clock() -> Result<File> {
    let clock = unsafe { libc::timerfd_create(libc::CLOCK_REALTIME, libc::TFD_CLOEXEC) };
    if clock < 0 {
        return Err(Error::last_os_error());
    }
    let clock = unsafe { OwnedFd::from_raw_fd(clock) };
    let mut never: libc::itimerspec = unsafe { mem::zeroed() };
    never.it_value.tv_sec = libc::time_t::MAX;
    let set = unsafe {
        libc::timerfd_settime(
            clock.as_raw_fd(),
            libc::TFD_TIMER_ABSTIME | libc::TFD_TIMER_CANCEL_ON_SET,
            &never,
            ptr::null_mut(),
        )
    };
    if set < 0 {
        return Err(Error::last_os_error());
    }
    Ok(File::from(clock))
}

pub(super) fn has_jumped(clock: &mut impl Read) -> Result<bool> {
    let mut expirations = [0; EXPIRATIONS];
    match clock.read_exact(&mut expirations) {
        Ok(()) => Ok(false),
        Err(error) if error.raw_os_error() == Some(libc::ECANCELED) => Ok(true),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Says(i32);

    impl Read for Says {
        fn read(
            &mut self,
            _: &mut [u8],
        ) -> Result<usize> {
            Err(Error::from_raw_os_error(self.0))
        }
    }

    #[test]
    fn only_a_cancelled_wait_is_a_jump() {
        assert!(has_jumped(&mut Says(libc::ECANCELED)).unwrap());
        assert!(!has_jumped(&mut [0_u8; EXPIRATIONS].as_slice()).unwrap());
        let gone = has_jumped(&mut Says(libc::EBADF)).unwrap_err();
        assert_eq!(gone.raw_os_error(), Some(libc::EBADF));
    }

    #[test]
    fn the_system_gives_a_clock_that_never_rings() {
        let clock = jump_clock().unwrap();
        let mut left: libc::itimerspec = unsafe { mem::zeroed() };
        let read = unsafe { libc::timerfd_gettime(clock.as_raw_fd(), &mut left) };
        assert_eq!(read, 0);
        assert!(left.it_value.tv_sec > 0);
    }
}
