use std::collections::{BTreeMap, BTreeSet};

use super::{validate, FormField, SecretState};
use crate::domain::ArrowVariable;

#[derive(Clone, Default, PartialEq)]
pub struct VariableDraft {
    saved: Vec<FormField>,
    edits: BTreeMap<String, String>,
}

fn is_change(
    saved: &FormField,
    value: &str,
) -> bool {
    match saved.secret {
        Some(_) => !value.is_empty(),
        None => value != saved.value,
    }
}

impl VariableDraft {
    fn saved_field(
        &self,
        name: &str,
    ) -> Option<&FormField> {
        self.saved.iter().find(|field| field.variable.name == name)
    }

    pub fn read_again(
        &mut self,
        saved: Vec<FormField>,
    ) {
        let secrets: BTreeSet<String> = self
            .saved
            .iter()
            .filter(|field| field.secret.is_some())
            .map(|field| field.variable.name.clone())
            .collect();
        self.saved = saved;
        let edits = std::mem::take(&mut self.edits);
        self.edits = edits
            .into_iter()
            .filter(|(name, value)| {
                let field = self.saved_field(name);
                field.is_some_and(|field| {
                    let is_as_secret = field.secret.is_some() == secrets.contains(name);
                    is_as_secret && (field.secret.is_some() || is_change(field, value))
                })
            })
            .collect();
    }

    fn edited(
        &self,
        field: &FormField,
    ) -> FormField {
        let Some(value) = self.edits.get(&field.variable.name) else {
            return field.clone();
        };
        let error = validate(&field.variable, value);
        if field.secret.is_none() {
            return FormField {
                error,
                value: value.clone(),
                ..field.clone()
            };
        }
        FormField {
            error,
            secret: Some(match value.is_empty() {
                true => SecretState::Empty,
                false => SecretState::Typed,
            }),
            ..field.clone()
        }
    }

    pub fn fields(&self) -> Vec<FormField> {
        self.saved.iter().map(|field| self.edited(field)).collect()
    }

    pub fn set(
        &mut self,
        name: &str,
        value: &str,
    ) {
        let Some(field) = self.saved_field(name) else {
            return;
        };
        match is_change(field, value) {
            true => self.edits.insert(name.into(), value.into()),
            false => self.edits.remove(name),
        };
    }

    pub fn clear(
        &mut self,
        name: &str,
    ) {
        self.edits.insert(name.into(), String::new());
    }

    pub fn is_changed(&self) -> bool {
        !self.edits.is_empty()
    }

    pub fn can_be_saved(&self) -> bool {
        self.is_changed() && self.fields().iter().all(|field| field.error.is_none())
    }

    pub fn drop_edits(&mut self) {
        self.edits.clear();
    }

    pub fn drop_edit(
        &mut self,
        name: &str,
        value: &str,
    ) {
        if self.edits.get(name).map(String::as_str) == Some(value) {
            self.edits.remove(name);
        }
    }

    pub fn changes(&self) -> Vec<(ArrowVariable, String)> {
        self.saved
            .iter()
            .filter_map(|field| {
                let value = self.edits.get(&field.variable.name)?;
                Some((field.variable.clone(), value.clone()))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::variable_form::{field_kind, FieldError};
    use crate::domain::VariableType;

    fn draft_of(saved: Vec<FormField>) -> VariableDraft {
        VariableDraft {
            saved,
            edits: BTreeMap::new(),
        }
    }

    fn field(
        name: &str,
        var_type: VariableType,
        value: &str,
        secret: Option<SecretState>,
    ) -> FormField {
        let variable = ArrowVariable {
            name: name.into(),
            description: String::new(),
            var_type,
            default: None,
            values: None,
            min: None,
            max: Some(10.0),
            sensitive: Some(secret.is_some()),
        };
        FormField {
            kind: field_kind(&variable),
            value: value.into(),
            secret,
            error: None,
            variable,
        }
    }

    fn slots(value: &str) -> FormField {
        field("SLOTS", VariableType::Number, value, None)
    }

    fn token(state: SecretState) -> FormField {
        field("TOKEN", VariableType::String, "", Some(state))
    }

    fn draft() -> VariableDraft {
        draft_of(vec![slots("4"), token(SecretState::Saved)])
    }

    fn named(draft: &VariableDraft) -> Vec<(String, String)> {
        let changes = draft.changes().into_iter();
        changes
            .map(|(variable, value)| (variable.name, value))
            .collect()
    }

    #[test]
    fn only_what_differs_from_what_is_saved_is_a_change() {
        for (name, value, is_changed, can_be_saved) in [
            ("SLOTS", "8", true, true),
            ("SLOTS", "4", false, false),
            ("SLOTS", "80", true, false),
            ("SLOTS", "", true, true),
            ("TOKEN", "hunter2", true, true),
            ("TOKEN", "", false, false),
            ("UNKNOWN", "1", false, false),
        ] {
            let mut draft = draft();
            draft.set(name, value);
            let read = (draft.is_changed(), draft.can_be_saved());
            assert_eq!(read, (is_changed, can_be_saved), "{name}={value}");
        }
    }

    #[test]
    fn a_field_shows_what_was_typed_and_a_secret_only_that_something_was() {
        let mut draft = draft();
        draft.set("SLOTS", "80");
        draft.set("TOKEN", "hunter2");
        assert_eq!(
            draft.fields(),
            [
                FormField {
                    error: Some(FieldError::AboveMax(10.0)),
                    ..slots("80")
                },
                token(SecretState::Typed),
            ]
        );
        draft.clear("TOKEN");
        assert_eq!(draft.fields()[1], token(SecretState::Empty));
        assert_eq!(
            named(&draft),
            [
                ("SLOTS".to_string(), "80".to_string()),
                ("TOKEN".to_string(), String::new()),
            ]
        );
        draft.drop_edits();
        assert!(!draft.is_changed());
    }

    #[test]
    fn what_is_saved_meanwhile_keeps_the_edits_that_still_differ() {
        let mut draft = draft();
        draft.set("SLOTS", "8");
        draft.set("TOKEN", "hunter2");
        draft.read_again(vec![slots("8"), token(SecretState::Saved)]);
        assert_eq!(
            named(&draft),
            [("TOKEN".to_string(), "hunter2".to_string())]
        );
        draft.read_again(vec![slots("8")]);
        assert!(!draft.is_changed());
    }

    #[test]
    fn what_was_typed_goes_when_its_variable_becomes_a_secret_or_stops_being_one() {
        let ordinary = |value| field("TOKEN", VariableType::String, value, None);
        let secret = || token(SecretState::Saved);
        for (before, typed, after) in [
            (secret(), "hunter2", ordinary("")),
            (ordinary("open"), "", secret()),
            (ordinary("open"), "door", secret()),
        ] {
            let mut draft = draft_of(vec![slots("4"), before]);
            draft.set("SLOTS", "8");
            draft.set("TOKEN", typed);
            assert_eq!(named(&draft).len(), 2, "{typed}");
            draft.read_again(vec![slots("4"), after]);
            assert_eq!(named(&draft), [("SLOTS".to_string(), "8".to_string())]);
        }
    }

    #[test]
    fn a_value_typed_while_the_one_before_was_being_saved_stays() {
        let mut draft = draft();
        draft.set("TOKEN", "typed later");
        draft.drop_edit("TOKEN", "hunter2");
        assert!(draft.is_changed());
        draft.drop_edit("TOKEN", "typed later");
        assert!(!draft.is_changed());
    }
}
