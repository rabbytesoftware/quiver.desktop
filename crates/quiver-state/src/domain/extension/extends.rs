use serde::{Deserialize, Serialize};

use super::AcceptedType;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Extends {
    pub namespace: String,
    pub extension_type: String,
}

impl Extends {
    pub fn label_in(
        &self,
        accepts: &[AcceptedType],
    ) -> String {
        let accepted = accepts.iter().find(|kind| kind.key == self.extension_type);
        accepted
            .map_or(&self.extension_type, |kind| &kind.label)
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_type_has_the_word_of_its_app_or_else_its_own_key() {
        let accepts = [AcceptedType {
            key: "theme".into(),
            label: "Theme".into(),
            plural: "Themes".into(),
        }];
        for (extension_type, expected) in [("theme", "Theme"), ("tool", "tool")] {
            let extends = Extends {
                namespace: "github.com/x/app".into(),
                extension_type: extension_type.into(),
            };
            assert_eq!(extends.label_in(&accepts), expected);
        }
    }
}
