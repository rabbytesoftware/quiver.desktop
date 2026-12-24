#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ActionFailure {
    pub status: Option<u16>,
    pub message: String,
}
