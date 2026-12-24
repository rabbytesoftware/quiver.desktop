use crate::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadFailure {
    NotFound,
    Refused(String),
}

impl ReadFailure {
    pub(super) fn of(error: &Error) -> Self {
        match error.is_not_found() {
            true => Self::NotFound,
            false => Self::Refused(error.to_string()),
        }
    }
}
