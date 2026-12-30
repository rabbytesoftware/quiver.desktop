use super::HistoryCursor;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HistoryStep {
    pub cursor: HistoryCursor,
    pub text: String,
}
