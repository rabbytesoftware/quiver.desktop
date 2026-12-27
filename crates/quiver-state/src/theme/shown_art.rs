use quiver_theme::{Color, Tint};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShownArt {
    Nothing,
    NoPicture { hue: f32 },
    Grey,
    Colored(Color),
}

impl ShownArt {
    pub fn tint(self) -> Tint {
        match self {
            Self::Nothing => Tint::UNFOCUSED,
            Self::NoPicture { hue } => Tint::of_hue(hue),
            Self::Grey => Tint::GREY,
            Self::Colored(color) => Tint::of(color),
        }
    }
}
