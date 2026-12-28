use crate::arrow_details::tries::ClosedRun;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeSource {
    Try,
    Job { id: String, run: Option<ClosedRun> },
    Run(ClosedRun),
    LostTrack,
    Unfit,
}
