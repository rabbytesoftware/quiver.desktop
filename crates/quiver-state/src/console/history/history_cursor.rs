#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct HistoryCursor {
    pub index: Option<usize>,
    pub draft: String,
}
