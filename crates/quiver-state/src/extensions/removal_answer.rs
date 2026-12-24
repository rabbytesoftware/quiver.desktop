#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemovalAnswer {
    Started,
    UnderWay,
    StillGoing,
    ExtensionStays {
        extensions: Vec<String>,
        message: String,
    },
    Refused(String),
}
