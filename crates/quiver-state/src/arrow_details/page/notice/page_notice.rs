use super::{NoticeAction, NoticeSource};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageNotice {
    pub line: String,
    pub short: String,
    pub source: NoticeSource,
    pub action: Option<NoticeAction>,
}

impl PageNotice {
    pub fn can_be_closed(&self) -> bool {
        match self.source {
            NoticeSource::Try | NoticeSource::Job { .. } | NoticeSource::Run(_) => true,
            NoticeSource::CoreAway | NoticeSource::LostTrack => false,
        }
    }
}
