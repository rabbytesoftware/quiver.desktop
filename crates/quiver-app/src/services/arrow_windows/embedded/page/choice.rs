#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Choice {
    Stay,
    Download,
    Browser,
    Ignore,
}
