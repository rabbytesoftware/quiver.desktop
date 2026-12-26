#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Completion {
    pub line: String,
    pub candidates: Vec<String>,
}
