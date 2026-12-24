#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemovalAnswer {
    Started,
    StillGoing,
    ExtensionStays {
        extensions: Vec<String>,
        message: String,
    },
    Refused(String),
}
