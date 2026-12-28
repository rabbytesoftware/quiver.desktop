use super::NoticeSource;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageNotice {
    pub line: String,
    pub short: String,
    pub source: NoticeSource,
}

impl PageNotice {
    pub fn can_be_closed(&self) -> bool {
        match self.source {
            NoticeSource::Job { .. } | NoticeSource::Run(_) => true,
            NoticeSource::LostTrack | NoticeSource::Unfit => false,
        }
    }
}
