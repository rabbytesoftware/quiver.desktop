use super::{NoticeAction, NoticeSource};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageNotice {
    pub line: String,
    pub source: NoticeSource,
    pub action: Option<NoticeAction>,
}

impl PageNotice {
    pub fn can_be_closed(&self) -> bool {
        self.source != NoticeSource::LostTrack
    }
}
