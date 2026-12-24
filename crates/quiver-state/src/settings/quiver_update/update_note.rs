#[derive(Clone, PartialEq, Eq, Debug)]
pub enum UpdateNote {
    Failure(String),
    FailedRun(Option<String>),
    UpToDate,
    None,
}
