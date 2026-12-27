use quiver_theme::art::ArtGround;
use quiver_theme::Color;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShownArt {
    Nothing,
    NoPicture { hue: f32 },
    Grey,
    Colored(Color),
}

impl ShownArt {
    pub(super) fn ground(self) -> ArtGround {
        match self {
            Self::Colored(color) => ArtGround::OfIcon(color),
            Self::NoPicture { hue } => ArtGround::OfHue(hue),
            Self::Nothing | Self::Grey => ArtGround::Neutral,
        }
    }
}
