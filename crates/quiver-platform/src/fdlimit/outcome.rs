#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Raised { from: u64, to: u64 },
    AlreadyGenerous(u64),
    Failed(String),
}

impl std::fmt::Display for Outcome {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            Self::Raised { from, to } => {
                write!(f, "raised the open-file soft limit from {from} to {to}")
            }
            Self::AlreadyGenerous(soft) => {
                write!(f, "open-file soft limit is already {soft}")
            }
            Self::Failed(why) => {
                write!(f, "could not raise the open-file limit: {why}")
            }
        }
    }
}
