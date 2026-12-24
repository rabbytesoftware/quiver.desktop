use gpui::Hsla;

pub(crate) struct SmallButtonPaint {
    pub ink: Hsla,
    pub fill: Option<Hsla>,
    pub hover: Hsla,
    pub text: f32,
    pub weight: f32,
}
