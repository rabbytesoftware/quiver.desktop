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

pub(crate) fn between(
    from: f32,
    to: f32,
    share: f32,
) -> f32 {
    from + (to - from) * share
}

impl DrawnMark {
    pub fn towards(
        self,
        other: Self,
        share: f32,
    ) -> Self {
        Self {
            left: between(self.left, other.left, share),
            top: between(self.top, other.top, share),
            side: between(self.side, other.side, share),
            radius: between(self.radius, other.radius, share),
            text: between(self.text, other.text, share).round(),
            tracking: between(self.tracking, other.tracking, share),
            opacity: between(self.opacity, other.opacity, share),
        }
    }
}
