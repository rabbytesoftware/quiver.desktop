use std::fmt;

use super::{field_kind, validate, FieldError, FieldKind, SecretState};
use crate::arrow_details::release_variables::RELEASE_VARIABLE_NAMES;
use crate::domain::{ArrowDetail, ArrowState, ArrowVariable};
use crate::hidden::Hidden;
use crate::saved_settings::{is_sensitive, SavedArrow, SavedSettings, SecretName};

#[derive(Clone, PartialEq)]
pub struct FormField {
    pub variable: ArrowVariable,
    pub kind: FieldKind,
    pub value: String,
    pub secret: Option<SecretState>,
    pub error: Option<FieldError>,
}

impl fmt::Debug for FormField {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let Self {
            variable,
            kind,
            value: _,
            secret,
            error,
        } = self;
        f.debug_struct("FormField")
            .field("variable", variable)
            .field("kind", kind)
            .field("value", &Hidden)
            .field("secret", secret)
            .field("error", error)
            .finish()
    }
}

fn secret_state(
    name: &SecretName,
    settings: &SavedSettings,
    saved: &SavedArrow,
) -> SecretState {
    if settings.is_for_next_run(name) {
        return SecretState::ForNextRun;
    }
    if saved.not_saved.contains(&name.variable) && !settings.is_in_memory(name) {
        return SecretState::NotSaved;
    }
    let is_in_file = saved.values.contains_key(&name.variable);
    match is_in_file || saved.accounts.contains_key(&name.variable) {
        true => SecretState::Saved,
        false => SecretState::Empty,
    }
}

fn shown(
    variable: &ArrowVariable,
    saved: &SavedArrow,
) -> String {
    if is_sensitive(variable) {
        return String::new();
    }
    saved
        .values
        .get(&variable.name)
        .or(variable.default.as_ref())
        .cloned()
        .unwrap_or_default()
}

pub fn settable(detail: &ArrowDetail) -> impl Iterator<Item = &ArrowVariable> {
    detail
        .variables
        .iter()
        .filter(|variable| !RELEASE_VARIABLE_NAMES.contains(&variable.name.as_str()))
}

pub fn form_fields(
    host: &str,
    detail: &ArrowDetail,
    settings: &SavedSettings,
) -> Vec<FormField> {
    let saved = settings.of(host, &detail.namespace);
    settable(detail)
        .map(|variable| {
            let name = SecretName::new(host, &detail.namespace, &variable.name);
            let value = shown(variable, &saved);
            FormField {
                kind: field_kind(variable),
                error: validate(variable, &value),
                value,
                secret: is_sensitive(variable).then(|| secret_state(&name, settings, &saved)),
                variable: variable.clone(),
            }
        })
        .collect()
}

pub fn applies_from_next_start(state: ArrowState) -> bool {
    matches!(state, ArrowState::Running | ArrowState::Detached)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::domain::VariableType;
    use crate::i18n::en::arrow_page::settings;
    use crate::saved_settings::{MemorySecrets, MemorySettingsFile};

    const HOST: &str = "local";
    const GAME: &str = "game@stable";

    fn variable(
        name: &str,
        var_type: VariableType,
        default: Option<&str>,
        sensitive: bool,
    ) -> ArrowVariable {
        ArrowVariable {
            name: name.into(),
            description: String::new(),
            var_type,
            default: default.map(Into::into),
            values: None,
            min: None,
            max: Some(10.0),
            sensitive: Some(sensitive),
        }
    }

    #[test]
    fn a_field_does_not_tell_its_value() {
        let variable = variable("PORT", VariableType::String, None, false);
        let field = FormField {
            kind: FieldKind::Text,
            value: "hunter2".into(),
            secret: None,
            error: None,
            variable: variable.clone(),
        };
        assert_eq!(
            format!("{field:?}"),
            format!(
                "FormField {{ variable: {variable:?}, kind: Text, value: [hidden], secret: None, \
                 error: None }}"
            )
        );
    }

    #[tokio::test]
    async fn the_form_starts_from_what_is_saved_and_never_shows_a_secret() {
        let secrets = MemorySecrets::default();
        let file = Arc::new(MemorySettingsFile::default());
        let saved = SavedSettings::new(file, Arc::new(secrets.clone()));
        let slots = variable("SLOTS", VariableType::Number, Some("4"), false);
        let world = variable("WORLD", VariableType::String, Some("flat"), false);
        let token = variable("TOKEN", VariableType::String, Some("x"), true);
        let key = variable("KEY", VariableType::String, None, true);
        let pin = variable("PIN", VariableType::Number, None, true);
        let was_ordinary = variable("SEED", VariableType::String, None, false);
        saved
            .start_saving(HOST, GAME)
            .save(&was_ordinary, "1")
            .await
            .unwrap();
        let seed = variable("SEED", VariableType::String, None, true);
        saved
            .start_saving(HOST, GAME)
            .save(&slots, "8")
            .await
            .unwrap();
        saved
            .start_saving(HOST, GAME)
            .save(&token, "hunter2")
            .await
            .unwrap();
        secrets.refuse();
        saved
            .start_saving(HOST, GAME)
            .save(&key, "hunter3")
            .await
            .unwrap();
        let detail = ArrowDetail {
            namespace: GAME.into(),
            variables: vec![
                slots,
                world,
                token,
                key,
                pin,
                seed,
                variable(RELEASE_VARIABLE_NAMES[0], VariableType::String, None, false),
            ],
            ..ArrowDetail::default()
        };
        let shown: Vec<(String, String, Option<SecretState>)> = form_fields(HOST, &detail, &saved)
            .into_iter()
            .map(|field| (field.variable.name, field.value, field.secret))
            .collect();
        let row = |name: &str, value: &str, secret| (name.to_string(), value.to_string(), secret);
        assert_eq!(
            shown,
            [
                row("SLOTS", "8", None),
                row("WORLD", "flat", None),
                row("TOKEN", "", Some(SecretState::Saved)),
                row("KEY", "", Some(SecretState::ForNextRun)),
                row("PIN", "", Some(SecretState::Empty)),
                row("SEED", "", Some(SecretState::Saved)),
            ]
        );
        assert_eq!(SecretState::ForNextRun.label(), Some(settings::NOT_SAVED));
    }

    #[tokio::test]
    async fn a_field_says_at_the_next_start_that_its_value_was_not_saved() {
        let (secrets, file) = (MemorySecrets::default(), MemorySettingsFile::default());
        let open = |file| SavedSettings::new(Arc::new(file), Arc::new(secrets.clone()));
        let saved = open(file.clone());
        let token = variable("TOKEN", VariableType::String, None, true);
        saved
            .start_saving(HOST, GAME)
            .save(&token, "one")
            .await
            .unwrap();
        let (tell, told) = std::sync::mpsc::channel();
        let written = file.clone();
        secrets.before_next_use(move || tell.send(written.lock().clone()).unwrap());
        saved
            .start_saving(HOST, GAME)
            .save(&token, "typed last")
            .await
            .unwrap();
        let closed_in_between = told.recv().unwrap();
        assert!(!format!("{closed_in_between:?}").contains("typed last"));

        let file_at_the_next_start = MemorySettingsFile::default();
        *file_at_the_next_start.lock() = closed_in_between;
        let next = open(file_at_the_next_start);
        let detail = ArrowDetail {
            namespace: GAME.into(),
            variables: vec![token.clone()],
            ..ArrowDetail::default()
        };
        let state = || form_fields(HOST, &detail, &next)[0].secret;
        assert_eq!(state(), Some(SecretState::NotSaved));
        assert_eq!(SecretState::NotSaved.label(), Some(settings::NOT_SAVED));
        next.start_saving(HOST, GAME)
            .save(&token, "again")
            .await
            .unwrap();
        assert_eq!(state(), Some(SecretState::Saved));
    }

    #[test]
    fn only_a_running_arrow_keeps_the_old_values() {
        assert!(applies_from_next_start(ArrowState::Running));
        assert!(!applies_from_next_start(ArrowState::Ready));
    }
}
