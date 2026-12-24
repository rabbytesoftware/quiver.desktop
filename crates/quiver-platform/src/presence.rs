#[cfg(target_os = "linux")]
use crate::linux as system;
#[cfg(target_os = "macos")]
use crate::macos as system;
#[cfg(windows)]
use crate::windows as system;
use crate::Result;

#[must_use]
pub fn is_seen() -> bool {
    system::is_seen()
}

pub fn on_return(tell: impl Fn() + Send + Sync + 'static) -> Result<()> {
    system::on_return(tell)
}
