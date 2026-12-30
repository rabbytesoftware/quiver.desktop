#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PageState {
    #[default]
    Loading,
    Failed,
    Empty,
    Shown,
}

impl PageState {
    pub fn unread(has_failed: bool) -> Self {
        match has_failed {
            true => Self::Failed,
            false => Self::Loading,
        }
    }
}
