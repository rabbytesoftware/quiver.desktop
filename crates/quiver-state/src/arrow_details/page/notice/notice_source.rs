use crate::arrow_details::tries::ClosedRun;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeSource {
    Run(ClosedRun),
    LostTrack,
    Unfit,
}
