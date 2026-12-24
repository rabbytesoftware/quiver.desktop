#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub(in crate::instance) use unix::{reach, Doorbell};
#[cfg(windows)]
pub(in crate::instance) use windows::{reach, Doorbell};
