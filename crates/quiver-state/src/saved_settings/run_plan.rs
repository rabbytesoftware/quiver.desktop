use std::collections::BTreeMap;

use super::{SavedArrow, SecretName, UnsavedValues};

#[derive(Default, PartialEq, Eq)]
pub(super) struct RunPlan {
    pub(super) known: BTreeMap<String, String>,
    pub(super) accounts: Vec<SecretName>,
}

impl RunPlan {
    pub(super) fn of(
        names: Vec<SecretName>,
        saved: &SavedArrow,
        unsaved: &UnsavedValues,
    ) -> Self {
        let mut plan = Self::default();
        for name in names {
            let in_file = saved.values.get(&name.variable).map(String::as_str);
            if let Some(value) = unsaved.get(&name).or(in_file) {
                plan.known.insert(name.variable, value.into());
                continue;
            }
            let account = saved.accounts.get(&name.variable);
            plan.accounts
                .extend(account.map(|account| name.in_account(account)));
        }
        plan
    }
}
