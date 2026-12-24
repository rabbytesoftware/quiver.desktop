#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeSource {
    Try,
    Job(String),
    Run,
    LostTrack,
}
