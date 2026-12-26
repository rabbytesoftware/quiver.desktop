mod dominant_color;
mod drawn_tone;
mod edge_color;
mod foot;
mod picture;
mod scaled;
mod side;
mod surface;

pub use dominant_color::dominant_color;
pub use drawn_tone::DrawnTone;
pub use foot::Foot;
pub use picture::Picture;
pub use scaled::scaled_to_cover;
pub use side::Side;
pub use surface::{edge_color, Surface};
