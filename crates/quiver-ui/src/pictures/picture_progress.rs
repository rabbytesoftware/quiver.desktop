#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PictureProgress {
    Loading,
    Shown,
    Failed,
}
