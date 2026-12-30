use std::fmt;

use serde::Deserialize;

use crate::domain::LastReturn;
use crate::hidden::Hidden;

#[derive(Clone, Default, PartialEq, Eq, Deserialize)]
pub struct OutputDto {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub execution_id: Option<String>,
}

impl OutputDto {
    pub fn is_of(
        &self,
        run: &LastReturn,
    ) -> bool {
        self.execution_id.is_none() || self.execution_id == run.execution_id
    }
}

impl fmt::Debug for OutputDto {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let Self {
            text: _,
            execution_id,
        } = self;
        f.debug_struct("OutputDto")
            .field("text", &Hidden)
            .field("execution_id", execution_id)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_program_printed_is_not_told_in_a_log() {
        let output = OutputDto {
            text: "hunter2".into(),
            execution_id: None,
        };
        let told = "OutputDto { text: [hidden], execution_id: None }";
        assert_eq!(format!("{output:?}"), told);
    }
}
