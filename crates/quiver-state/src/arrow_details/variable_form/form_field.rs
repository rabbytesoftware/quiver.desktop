use super::{field_kind, validate, FieldError, FieldKind, SecretState};
use crate::arrow_details::release_variables::RELEASE_VARIABLE_NAMES;
use crate::domain::{ArrowDetail, ArrowState, ArrowVariable};
use crate::saved_settings::{is_sensitive, SavedArrow, SavedSettings, SecretName};

#[derive(Debug, Clone, PartialEq)]
pub struct FormField {
    pub variable: ArrowVariable,
    pub kind: FieldKind,
    pub value: String,
    pub secret: Option<SecretState>,
    pub error: Option<FieldError>,
}

fn secret_state(
    name: &SecretName,
    settings: &SavedSettings,
    saved: &SavedArrow,
) -> SecretState {
    if settings.is_for_next_run(name) {
        return SecretState::ForNextRun;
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

pub fn form_fields(
    host: &str,
    detail: &ArrowDetail,
    settings: &SavedSettings,
) -> Vec<FormField> {
    let saved = settings.of(host, &detail.namespace);
    detail
        .variables
        .iter()
        .filter(|variable| !RELEASE_VARIABLE_NAMES.contains(&variable.name.as_str()))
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
        saved.save(HOST, GAME, &was_ordinary, "1").await.unwrap();
        let seed = variable("SEED", VariableType::String, None, true);
        saved.save(HOST, GAME, &slots, "8").await.unwrap();
        saved.save(HOST, GAME, &token, "hunter2").await.unwrap();
        secrets.refuse();
        saved.save(HOST, GAME, &key, "hunter3").await.unwrap();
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

    #[test]
    fn only_a_running_arrow_keeps_the_old_values() {
        assert!(applies_from_next_start(ArrowState::Running));
        assert!(!applies_from_next_start(ArrowState::Ready));
    }
}
