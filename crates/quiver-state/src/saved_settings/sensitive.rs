use std::collections::BTreeMap;

use tokio::time::{timeout_at, Instant};

use super::keychain::{refused, Reading};
use super::run_plan::RunPlan;
use super::{hold, SavedSettings, SecretName};
use crate::domain::ArrowVariable;

pub fn is_sensitive(variable: &ArrowVariable) -> bool {
    variable.sensitive == Some(true)
}

impl SavedSettings {
    pub fn is_for_next_run(
        &self,
        name: &SecretName,
    ) -> bool {
        self.unsaved.read(|unsaved| unsaved.is_refused(name))
    }

    pub fn is_in_memory(
        &self,
        name: &SecretName,
    ) -> bool {
        self.unsaved.read(|unsaved| unsaved.get(name).is_some())
    }

    pub fn run_accepted(
        &self,
        host: &str,
        arrow: &str,
        read: &[String],
        sent: &BTreeMap<String, String>,
    ) {
        let was_used = |name: &SecretName, value: &str| {
            let was_sent = sent.get(&name.variable).map(String::as_str) == Some(value);
            was_sent && name.belongs_to(host, arrow) && read.contains(&name.variable)
        };
        let used_up = self.change(host, |saved, unsaved| {
            for name in unsaved.used_up(was_used) {
                unsaved.remove(&name);
                saved.take_mark_off(&name);
            }
        });
        if let Err(err) = used_up {
            log::warn!("saved settings: {err}");
        }
    }

    fn plan(
        &self,
        host: &str,
        arrow: &str,
        variables: &[ArrowVariable],
    ) -> crate::Result<RunPlan> {
        let _writing = hold(&self.writing);
        let saved = self
            .read_host(host)?
            .arrows
            .remove(arrow)
            .unwrap_or_default();
        let names = variables
            .iter()
            .map(|variable| SecretName::new(host, arrow, &variable.name))
            .collect();
        Ok(self
            .unsaved
            .read(|unsaved| RunPlan::of(names, &saved, unsaved)))
    }

    fn protect_what_became_sensitive(
        &self,
        host: &str,
        arrow: &str,
        variables: &[ArrowVariable],
    ) {
        let saved = self.of(host, arrow);
        let names = variables
            .iter()
            .filter(|variable| is_sensitive(variable) && saved.values.contains_key(&variable.name))
            .map(|variable| SecretName::new(host, arrow, &variable.name));
        for name in names {
            if let Err(err) = self.protect(&name) {
                log::warn!("saved settings: {err}");
            }
        }
    }

    fn ask_for(
        &self,
        plan: &RunPlan,
    ) -> Vec<(SecretName, Reading)> {
        plan.accounts
            .iter()
            .map(|account| (account.clone(), self.read_secret(account)))
            .collect()
    }

    async fn read_all(
        &self,
        plan: &RunPlan,
    ) -> crate::Result<BTreeMap<String, String>> {
        let mut values = plan.known.clone();
        for (account, reading) in self.ask_for(plan) {
            let answer = reading
                .await
                .map_err(|message| refused(&account, message))?;
            values.extend(answer.map(|value| (account.variable, value)));
        }
        Ok(values)
    }

    pub async fn values_for_run(
        &self,
        host: &str,
        arrow: &str,
        variables: &[ArrowVariable],
    ) -> crate::Result<BTreeMap<String, String>> {
        self.fit(host, arrow, variables)?;
        self.protect_what_became_sensitive(host, arrow, variables);
        loop {
            let plan = self.plan(host, arrow, variables)?;
            let values = self.read_all(&plan).await;
            if plan.accounts.is_empty() || self.plan(host, arrow, variables)? == plan {
                return values;
            }
        }
    }

    pub async fn values_to_end(
        &self,
        host: &str,
        arrow: &str,
        variables: &[ArrowVariable],
        until: Instant,
    ) -> crate::Result<BTreeMap<String, String>> {
        self.fit(host, arrow, variables)?;
        let plan = self.plan(host, arrow, variables)?;
        let readings = self.ask_for(&plan);
        let mut values = plan.known;
        for (account, reading) in readings {
            match timeout_at(until, reading).await {
                Ok(Ok(answer)) => {
                    values.extend(answer.map(|value| (account.variable, value)));
                }
                Ok(Err(message)) => {
                    log::warn!(
                        "{arrow}: ending without a secret: {}",
                        refused(&account, message)
                    );
                }
                Err(_) => {
                    log::warn!(
                        "{arrow}: ending without {}, the keychain is silent",
                        account.variable
                    );
                }
            }
        }
        Ok(values)
    }
}
