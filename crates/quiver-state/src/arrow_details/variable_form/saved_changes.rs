use std::collections::BTreeMap;

use crate::domain::ArrowVariable;
use crate::i18n::en::arrow_page::arrow_settings as keys;
use crate::i18n::{Params, Translator};
use crate::refused::{reason_of, sentence, RefusedPress};
use crate::saved_settings::{SaveOutcome, Saving};
use crate::Error;

const NAMES: &str = ", ";
const BETWEEN_SENTENCES: &str = " ";

#[derive(Clone, Default, PartialEq)]
pub struct SavedChanges {
    pub done: Vec<(String, String)>,
    pub failed: BTreeMap<String, Error>,
    pub only_for_now: Vec<String>,
}

impl SavedChanges {
    pub fn refused(
        changes: Vec<(ArrowVariable, String)>,
        why: &Error,
    ) -> Self {
        let failed = changes.into_iter();
        Self {
            failed: failed
                .map(|(variable, _)| (variable.name, why.clone()))
                .collect(),
            ..Self::default()
        }
    }

    pub async fn write(
        saving: &Saving,
        changes: Vec<(ArrowVariable, String)>,
    ) -> Self {
        let mut written = Self::default();
        for (variable, value) in changes {
            match saving.save(&variable, &value).await {
                Ok(outcome) => {
                    if outcome == SaveOutcome::ForNextRun {
                        written.only_for_now.push(variable.name.clone());
                    }
                    written.done.push((variable.name, value));
                }
                Err(err) => {
                    written.failed.insert(variable.name, err);
                }
            }
        }
        written
    }

    pub fn refusal(
        &self,
        name: &str,
        tr: &Translator,
    ) -> Option<RefusedPress> {
        let not_saved = self.not_saved();
        if not_saved.is_empty() {
            return None;
        }
        let named = Params::new()
            .with("variables", not_saved.join(NAMES))
            .with("name", name);
        let title = tr.t_with(keys::NOT_SAVED, &named);
        Some(RefusedPress::saying(title, self.reason(tr)))
    }

    fn reason(
        &self,
        tr: &Translator,
    ) -> String {
        let kept = (!self.only_for_now.is_empty()).then(|| sentence(&tr.t(keys::NOT_IN_KEYCHAIN)));
        let mut reasons: Vec<String> = Vec::new();
        for reason in self
            .failed
            .values()
            .map(|why| reason_of(why, tr))
            .chain(kept)
        {
            if !reasons.contains(&reason) {
                reasons.push(reason);
            }
        }
        reasons.join(BETWEEN_SENTENCES)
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

    use crate::saved_settings::{
        in_memory_settings, MemorySecrets, MemorySettingsFile, SavedArrow, SavedSettings,
    };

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
        let written =
            SavedChanges::write(&settings.start_saving("local", "game@stable"), changes).await;
        assert_eq!(written.done, [("SLOTS".to_string(), "8".to_string())]);
        assert_eq!(written.not_saved(), ["PLAYERS"]);
        let saved = settings.of("local", "game@stable");
        assert_eq!(
            saved.values.into_iter().collect::<Vec<_>>(),
            [("SLOTS".to_string(), "8".to_string())]
        );
    }

    #[tokio::test]
    async fn an_arrow_removed_between_two_values_leaves_nothing() {
        let secrets = MemorySecrets::default();
        let settings = SavedSettings::new(
            Arc::new(MemorySettingsFile::default()),
            Arc::new(secrets.clone()),
        );
        let token = ArrowVariable {
            sensitive: Some(true),
            var_type: VariableType::String,
            ..number("TOKEN")
        };
        let removing = settings.clone();
        secrets.before_next_use(move || removing.forget("local", "game@stable").unwrap());
        let changes = vec![
            (token, "hunter2".to_string()),
            (number("SLOTS"), "8".to_string()),
        ];
        let saving = settings.start_saving("local", "game@stable");
        let written = SavedChanges::write(&saving, changes).await;
        assert_eq!(written.not_saved(), ["SLOTS"]);
        assert_eq!(settings.of("local", "game@stable"), SavedArrow::default());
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
        let written =
            SavedChanges::write(&settings.start_saving("local", "game@stable"), changes).await;
        assert_eq!(written.not_saved(), ["TOKEN"]);
        assert_eq!(written.failed, BTreeMap::new());
    }

    #[test]
    fn what_was_not_saved_is_one_refusal_with_each_reason_once() {
        let gone = || Error::ArrowGone;
        let both = "The arrow was removed or switched to another version. \
                    The keychain didn't take it.";
        for (failed, only_for_now, refusal) in [
            (vec![], vec![], None),
            (
                vec![("A", gone()), ("B", gone())],
                vec!["TOKEN"],
                Some(("Couldn't save A, B, TOKEN for Game", both)),
            ),
        ] {
            let failed = failed.into_iter().map(|(name, why)| (name.to_owned(), why));
            let written = SavedChanges {
                failed: failed.collect(),
                only_for_now: only_for_now.into_iter().map(Into::into).collect(),
                ..SavedChanges::default()
            };
            let wanted = refusal
                .map(|(title, reason)| RefusedPress::saying(title.to_owned(), reason.to_owned()));
            assert_eq!(written.refusal("Game", &Translator::default()), wanted);
        }
    }
}
