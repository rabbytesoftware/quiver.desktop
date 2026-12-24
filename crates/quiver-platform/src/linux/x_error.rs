use std::fmt::Display;

use crate::Error;

pub(super) fn x_error(error: impl Display) -> Error {
    Error::XServer(error.to_string())
}
