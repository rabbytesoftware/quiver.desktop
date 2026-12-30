use std::collections::BTreeMap;
use std::fmt;

use serde::Serialize;

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct SwitchRequestDto {
    pub selector: String,
    pub variables: BTreeMap<String, String>,
}

impl fmt::Debug for SwitchRequestDto {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let Self {
            selector,
            variables,
        } = self;
        f.debug_struct("SwitchRequestDto")
            .field("selector", selector)
            .field("variables", &variables.keys())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_switch_names_its_variables_and_does_not_tell_their_values() {
        let request = SwitchRequestDto {
            selector: "stable".into(),
            variables: BTreeMap::from([("TOKEN".to_owned(), "hunter2".to_owned())]),
        };
        assert_eq!(
            format!("{request:?}"),
            r#"SwitchRequestDto { selector: "stable", variables: ["TOKEN"] }"#
        );
    }
}
