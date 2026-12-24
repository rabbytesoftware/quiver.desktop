use quiver_theme::Color;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShownArt {
    Nothing,
    NoPicture { hue: f32 },
    Grey,
    Colored(Color),
}
