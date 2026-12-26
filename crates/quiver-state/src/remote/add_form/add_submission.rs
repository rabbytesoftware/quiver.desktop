use std::fmt;

use crate::hidden::Hidden;

#[derive(Clone, PartialEq, Eq)]
pub struct AddSubmission {
    pub name: String,
    pub url: String,
    pub code: String,
}

impl fmt::Debug for AddSubmission {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let Self {
            name,
            url: _,
            code: _,
        } = self;
        f.debug_struct("AddSubmission")
            .field("name", name)
            .field("url", &Hidden)
            .field("code", &Hidden)
            .finish()
    }
}
