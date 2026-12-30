#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphKind {
    Running,
    NeedsAttention,
    UpdateAvailable,
    Busy,
    Downloading,
    DownloadAtRest,
}
