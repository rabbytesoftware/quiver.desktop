#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DrawnMark {
    pub left: f32,
    pub top: f32,
    pub side: f32,
    pub radius: f32,
    pub text: f32,
    pub tracking: f32,
    pub opacity: f32,
}
