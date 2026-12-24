#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod linux_keyboard;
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

use std::sync::Arc;

pub(super) struct PageEars {
    pub drawn: Box<dyn Fn()>,
    #[cfg_attr(target_os = "macos", expect(dead_code))]
    pub chord: Option<Arc<dyn Fn(&'static str)>>,
}
