#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConsoleStage {
    pub(super) shown: f32,
    pub(super) is_leaving: bool,
}

impl ConsoleStage {
    pub const OPEN: Self = Self {
        shown: 1.0,
        is_leaving: false,
    };
}
