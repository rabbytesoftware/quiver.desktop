use crate::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadFailure {
    NotFound,
    Refused,
}

impl ReadFailure {
    pub(super) fn of(error: &Error) -> Self {
        match error.is_not_found() {
            true => Self::NotFound,
            false => Self::Refused,
        }
    }
}
