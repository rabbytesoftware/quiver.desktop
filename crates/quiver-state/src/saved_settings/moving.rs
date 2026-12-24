use std::collections::HashSet;

use super::{SavedArrow, SavedHost, SavedSettings, SecretName, SettingsError};
use crate::domain::{ArrowVariable, DownloadJob, DownloadStage};

fn split_missing(
    saved: &mut SavedArrow,
    names: &HashSet<&str>,
) -> SavedArrow {
    saved.values.retain(|name, _| names.contains(name.as_str()));
    let (kept, dropped) = std::mem::take(&mut saved.keychain)
        .into_iter()
        .partition(|(name, _)| names.contains(name.as_str()));
    saved.keychain = kept;
    saved.switched = false;
    SavedArrow {
        keychain: dropped,
        ..SavedArrow::default()
    }
}

fn move_arrow(
    saved: &mut SavedHost,
    host: &str,
    from: &str,
    to: &str,
) {
    let Some(mut arrow) = saved.arrows.remove(from) else {
        return;
    };
    arrow.switched = true;
    let Some(mut before) = saved.arrows.insert(to.into(), arrow.clone()) else {
        return;
    };
    before
        .keychain
        .retain(|name, _| !arrow.keychain.contains_key(name));
    saved.discard(host, before);
}

impl SavedSettings {
    pub fn move_to(
        &self,
        host: &str,
        from: &str,
        to: &str,
    ) -> Result<(), SettingsError> {
        self.change_host(host, |saved| move_arrow(saved, host, from, to))?;
        let moves = |name: &SecretName| name.host == host && name.arrow == from;
        if !self.for_next_run.read(|kept| kept.keys().any(moves)) {
            return Ok(());
        }
        self.for_next_run.update(|kept| {
            *kept = std::mem::take(kept)
                .into_iter()
                .map(|(mut name, value)| {
                    if moves(&name) {
                        name.arrow = to.into();
                    }
                    (name, value)
                })
                .collect();
        });
        Ok(())
    }

    pub fn forget(
        &self,
        host: &str,
        arrow: &str,
    ) -> Result<(), SettingsError> {
        self.change_host(host, |saved| {
            let Some(removed) = saved.arrows.remove(arrow) else {
                return;
            };
            saved.discard(host, removed);
        })?;
        self.drop_for_next_run(|name| name.host == host && name.arrow == arrow);
        Ok(())
    }

    pub(super) fn fit(
        &self,
        host: &str,
        arrow: &str,
        variables: &[ArrowVariable],
    ) -> Result<(), SettingsError> {
        if !self.of(host, arrow).switched {
            return Ok(());
        }
        let names = variables
            .iter()
            .map(|variable| variable.name.as_str())
            .collect();
        self.change_host(host, |saved| {
            let Some(kept) = saved.arrows.get_mut(arrow) else {
                return;
            };
            let dropped = split_missing(kept, &names);
            saved.discard(host, dropped);
        })?;
        self.settle(host);
        Ok(())
    }

    pub fn missed_switches<'a>(
        &self,
        host: &str,
        jobs: &'a [DownloadJob],
        in_library: impl Fn(&str) -> bool,
    ) -> Vec<(&'a str, &'a str)> {
        jobs.iter()
            .filter(|job| job.stage == DownloadStage::Done)
            .filter_map(|job| Some((job.namespace.as_str(), job.switch_to.as_deref()?)))
            .filter(|(from, to)| !in_library(from) && in_library(to))
            .filter(|(from, _)| !self.of(host, from).is_empty())
            .collect()
    }
}
