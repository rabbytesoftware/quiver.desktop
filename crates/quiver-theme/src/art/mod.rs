mod dominant_color;
mod edge_color;
mod picture;
mod scaled;
mod surface;

pub use dominant_color::{covering_color, dominant_color};
pub use picture::Picture;
pub use scaled::scaled_to_cover;
pub use surface::{edge_color, Foot, Side, Surface};
