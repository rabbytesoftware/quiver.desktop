mod edges;
mod frame;
mod place;
mod saved_window;
mod screen;
mod seen_window;
mod size;
mod sizes;
mod space;

pub use edges::Edges;
pub use frame::Frame;
pub use place::Place;
pub use saved_window::SavedWindow;
pub use screen::Screen;
pub use seen_window::SeenWindow;
pub use size::Size;
pub use sizes::Sizes;
pub use space::Space;

#[cfg(target_os = "linux")]
pub use crate::linux::space_of;
#[cfg(target_os = "macos")]
pub use crate::macos::space_of;
#[cfg(windows)]
pub use crate::windows::space_of;
