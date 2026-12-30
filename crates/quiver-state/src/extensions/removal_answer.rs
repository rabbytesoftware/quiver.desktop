#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemovalAnswer {
    Started,
    UnderWay,
    StillGoing,
    Gone,
    ExtensionStays {
        extensions: Vec<String>,
        message: String,
    },
    Refused(String),
}
