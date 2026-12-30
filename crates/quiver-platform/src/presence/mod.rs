mod comeback;
mod in_sight;

pub use comeback::Comeback;
#[cfg(not(windows))]
pub(crate) use in_sight::comes_back;
#[cfg(not(target_os = "macos"))]
pub(crate) use in_sight::one_is_in_sight;

#[cfg(target_os = "linux")]
pub use crate::linux::{Presence, Returns};
#[cfg(target_os = "macos")]
pub use crate::macos::{Presence, Returns};
#[cfg(windows)]
pub use crate::windows::{Presence, Returns};
