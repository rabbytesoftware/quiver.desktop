use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{SavedArrow, SecretName, UnsavedValues};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedHost {
    pub arrows: BTreeMap<String, SavedArrow>,
    pub to_delete: BTreeSet<SecretName>,
    pub library: BTreeSet<String>,
    pub held: BTreeSet<String>,
    #[serde(default)]
    pub switches: BTreeMap<String, String>,
    pub being_removed: bool,
}

impl SavedHost {
    pub(super) fn has_values(
        &self,
        unsaved: &UnsavedValues,
        host: &str,
        arrow: &str,
    ) -> bool {
        let in_file = self.arrows.get(arrow).is_some_and(SavedArrow::has_values);
        in_file || unsaved.has(host, arrow)
    }

    pub(super) fn mark_not_saved(
        &mut self,
        name: &SecretName,
    ) {
        let arrow = self.arrows.entry(name.arrow.clone()).or_default();
        arrow.not_saved.insert(name.variable.clone());
    }

    pub(super) fn take_mark_off(
        &mut self,
        name: &SecretName,
    ) {
        if let Some(arrow) = self.arrows.get_mut(&name.arrow) {
            arrow.not_saved.remove(&name.variable);
        }
    }

    pub(super) fn put(
        &mut self,
        name: &SecretName,
        value: &str,
    ) {
        let arrow = self.arrows.entry(name.arrow.clone()).or_default();
        arrow.values.insert(name.variable.clone(), value.into());
        arrow.values.retain(|_, value| !value.is_empty());
        arrow.not_saved.remove(&name.variable);
        let Some(account) = arrow.accounts.remove(&name.variable) else {
            return;
        };
        self.to_delete.insert(name.in_account(&account));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ConsentPermission, INTERNET};

    const HOST: &str = "local";
    const GAME: &str = "github.com/acme/game@stable";
    const ON_DISK: &str = include_str!("../../tests/fixtures/arrow-settings.json");

    fn account(own_part: &str) -> String {
        format!("{GAME}#{own_part}")
    }

    fn expected() -> SavedHost {
        let answer = ConsentPermission {
            kind: INTERNET.into(),
            arrow: "github.com/acme/game".into(),
            ports: vec!["GAME_PORT".into()],
        };
        let kept = account("5b0c7a6e-3f1d-4a53-9a57-0b0f6b3c1c11");
        let unused = account("0d7e4a52-8c7b-4d0e-8f43-2f2f5f2d7b22");
        let arrow = SavedArrow {
            values: [("GAME_PORT".into(), "25565".into())].into(),
            accounts: [("TOKEN".into(), kept)].into(),
            not_saved: ["ADMIN_PASSWORD".into()].into(),
            allowed: [("_execute".into(), vec![answer])].into(),
            switched: true,
        };
        SavedHost {
            arrows: [(GAME.into(), arrow)].into(),
            to_delete: [SecretName::new(HOST, &unused, "TOKEN")].into(),
            library: [GAME.into()].into(),
            held: ["github.com/acme/game@beta".into()].into(),
            switches: BTreeMap::new(),
            being_removed: false,
        }
    }

    #[test]
    fn a_file_in_the_form_of_the_first_release_is_read() {
        let hosts: BTreeMap<String, SavedHost> = serde_json::from_str(ON_DISK).unwrap();
        assert_eq!(hosts, BTreeMap::from([(HOST.into(), expected())]));
    }
}
