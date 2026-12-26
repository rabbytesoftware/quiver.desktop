#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub(super) use linux::NativePage;
#[cfg(target_os = "macos")]
pub(super) use macos::NativePage;
#[cfg(windows)]
pub(super) use windows::NativePage;
