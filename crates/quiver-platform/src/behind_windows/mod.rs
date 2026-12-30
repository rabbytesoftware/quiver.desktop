mod glass;

pub use glass::Glass;

#[cfg(windows)]
pub use crate::windows::GlassWatch;
