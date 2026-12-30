const END_SLACK: f64 = 24.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListRest {
    pub scrolled: f64,
    pub viewport: f64,
    pub content: f64,
}

impl ListRest {
    pub(super) fn is_at_top(&self) -> bool {
        self.scrolled <= 0.0
    }

    pub(super) fn is_at_end(&self) -> bool {
        self.content - (self.scrolled + self.viewport) <= END_SLACK
    }
}
