use gpui::FontWeight;
use quiver_theme::FontFamily;

pub(crate) struct SelectShape {
    pub height: f32,
    pub min_width: f32,
    pub max_width: Option<f32>,
    pub left: f32,
    pub right: f32,
    pub caret: f32,
    pub text: f32,
    pub weight: FontWeight,
    pub family: FontFamily,
}
