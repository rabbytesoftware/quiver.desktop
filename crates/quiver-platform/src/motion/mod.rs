mod motion_preference;

pub use motion_preference::MotionPreference;

#[cfg(target_os = "macos")]
pub use crate::macos::MotionWatch;
#[cfg(windows)]
pub use crate::windows::MotionWatch;
