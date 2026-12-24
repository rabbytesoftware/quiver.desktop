use std::collections::BTreeMap;

use crate::domain::ArrowVariable;
use crate::saved_settings::{SaveOutcome, SavedSettings};

#[derive(Clone, Default, PartialEq, Eq)]
pub struct SavedChanges {
    pub done: Vec<(String, String)>,
    pub failed: BTreeMap<String, String>,
    pub only_for_now: Vec<String>,
}

impl SavedChanges {
    pub async fn write(
        settings: &SavedSettings,
        host: &str,
        arrow: &str,
        changes: Vec<(ArrowVariable, String)>,
    ) -> Self {
        let mut written = Self::default();
        for (variable, value) in changes {
            match settings.save(host, arrow, &variable, &value).await {
                Ok(outcome) => {
                    if outcome == SaveOutcome::ForNextRun {
                        written.only_for_now.push(variable.name.clone());
                    }
                    written.done.push((variable.name, value));
                }
                Err(err) => {
                    written.failed.insert(variable.name, err.to_string());
                }
            }
        }
        written
    }

    pub fn not_saved(&self) -> Vec<&str> {
        self.failed
            .keys()
            .chain(&self.only_for_now)
            .map(String::as_str)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::VariableType;
    use std::sync::Arc;

    use crate::saved_settings::{in_memory_settings, MemorySecrets, MemorySettingsFile};

    fn number(name: &str) -> ArrowVariable {
        ArrowVariable {
            name: name.into(),
            description: String::new(),
            var_type: VariableType::Number,
            default: None,
            values: None,
            min: None,
            max: Some(10.0),
            sensitive: None,
        }
    }

    #[tokio::test]
    async fn one_value_that_cannot_be_saved_does_not_keep_the_others_back() {
        let settings = in_memory_settings();
        let changes = vec![
            (number("PLAYERS"), "80".to_string()),
            (number("SLOTS"), "8".to_string()),
        ];
        let written = SavedChanges::write(&settings, "local", "game@stable", changes).await;
        assert_eq!(written.done, [("SLOTS".to_string(), "8".to_string())]);
        assert_eq!(written.not_saved(), ["PLAYERS"]);
        let saved = settings.of("local", "game@stable");
        assert_eq!(
            saved.values.into_iter().collect::<Vec<_>>(),
            [("SLOTS".to_string(), "8".to_string())]
        );
    }

    #[tokio::test]
    async fn a_secret_the_keychain_refuses_is_not_saved() {
        let secrets = MemorySecrets::default();
        secrets.refuse();
        let file = Arc::new(MemorySettingsFile::default());
        let settings = SavedSettings::new(file, Arc::new(secrets));
        let token = ArrowVariable {
            sensitive: Some(true),
            var_type: VariableType::String,
            ..number("TOKEN")
        };
        let changes = vec![(token, "hunter2".to_string())];
        let written = SavedChanges::write(&settings, "local", "game@stable", changes).await;
        assert_eq!(written.not_saved(), ["TOKEN"]);
        assert_eq!(written.failed, BTreeMap::new());
    }
}
