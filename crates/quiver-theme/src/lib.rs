#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod art;
mod backing;
mod color;
mod contrast;
pub mod gradient;
mod layout;
mod lightness;
mod painted;
mod signals;
mod tint;
mod tokens;
mod window_coat;

pub use backing::system_backing;
pub use color::{Color, Oklch};
pub use contrast::{contrast, ink_on, NEAR_BLACK};
pub use layout::{FontFamily, Layout, Radius, TypeScale, LAYOUT};
pub use painted::{conditions, painted_tokens};
pub use signals::Signals;
pub use tint::Tint;
pub use tokens::{Mode, Tokens};
pub use window_coat::WindowCoat;
