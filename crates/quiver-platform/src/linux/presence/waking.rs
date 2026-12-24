use std::fs::File;
use std::io::{Error as IoError, Read};
use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd};
use std::{mem, ptr, thread};

use crate::{Error, Result};

const EXPIRATIONS: usize = mem::size_of::<u64>();

pub(super) fn on_waking(tell: impl Fn() + Send + 'static) -> Result<()> {
    let clock = clock_that_notices_a_jump().map_err(failed)?;
    thread::Builder::new()
        .name("quiver-waking".to_owned())
        .spawn(move || tell_each_jump(clock, tell))
        .map_err(failed)?;
    Ok(())
}

fn clock_that_notices_a_jump() -> std::io::Result<File> {
    let clock = unsafe { libc::timerfd_create(libc::CLOCK_REALTIME, libc::TFD_CLOEXEC) };
    if clock < 0 {
        return Err(IoError::last_os_error());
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
        return Err(IoError::last_os_error());
    }
    Ok(File::from(clock))
}

fn tell_each_jump(
    mut clock: impl Read,
    tell: impl Fn(),
) {
    let mut expirations = [0; EXPIRATIONS];
    while let Err(error) = clock.read_exact(&mut expirations) {
        if error.raw_os_error() != Some(libc::ECANCELED) {
            return;
        }
        tell();
    }
}

fn failed(error: IoError) -> Error {
    Error::Waking(error.to_string())
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::io::Result as IoResult;

    use super::*;

    struct Says(Vec<IoResult<usize>>);

    impl Read for Says {
        fn read(
            &mut self,
            _: &mut [u8],
        ) -> IoResult<usize> {
            self.0.pop().unwrap()
        }
    }

    #[test]
    fn each_jump_of_the_clock_is_told_until_the_clock_is_gone() {
        let says = |code| Err(IoError::from_raw_os_error(code));
        let clock = Says(vec![
            says(libc::EBADF),
            says(libc::ECANCELED),
            says(libc::EINTR),
            says(libc::ECANCELED),
        ]);
        let told = Cell::new(0);
        tell_each_jump(clock, || told.set(told.get() + 1));
        assert_eq!(told.get(), 2);
    }

    #[test]
    fn the_system_gives_a_clock_that_never_rings() {
        let clock = clock_that_notices_a_jump().unwrap();
        let mut left: libc::itimerspec = unsafe { mem::zeroed() };
        let read = unsafe { libc::timerfd_gettime(clock.as_raw_fd(), &mut left) };
        assert_eq!(read, 0);
        assert!(left.it_value.tv_sec > 0);
    }
}
