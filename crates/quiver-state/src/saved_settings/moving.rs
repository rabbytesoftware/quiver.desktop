use std::collections::HashSet;

use super::{SavedArrow, SavedHost, SavedSettings, SecretName};
use crate::domain::ArrowVariable;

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

fn rename_version(
    saved: &mut SavedHost,
    from: &str,
    to: &str,
) {
    saved.held.remove(from);
    saved.held.remove(to);
    if saved.library.remove(from) {
        saved.library.insert(to.into());
    }
}

fn replace_entry(
    saved: &mut SavedHost,
    host: &str,
    from: &str,
    to: &str,
) {
    let mut arrow = saved.arrows.remove(from).unwrap_or_default();
    arrow.switched = true;
    let Some(mut loser) = saved.arrows.insert(to.into(), arrow.clone()) else {
        return;
    };
    let is_overwritten =
        |name: &String, owner: &String| owner == to && arrow.keychain.contains_key(name);
    loser
        .keychain
        .retain(|name, owner| !is_overwritten(name, owner));
    saved.discard(host, loser);
}

impl SavedSettings {
    fn replace_for_next_run(
        &self,
        host: &str,
        from: &str,
        to: &str,
    ) {
        let changes = |name: &SecretName| name.belongs_to(host, from) || name.belongs_to(host, to);
        if !self.for_next_run.read(|kept| kept.keys().any(changes)) {
            return;
        }
        self.for_next_run.update(|kept| {
            *kept = std::mem::take(kept)
                .into_iter()
                .filter(|(name, _)| !name.belongs_to(host, to))
                .map(|(name, value)| (name.moved(host, from, to), value))
                .collect();
        });
    }

    pub fn move_to(
        &self,
        host: &str,
        from: &str,
        to: &str,
    ) -> crate::Result<()> {
        let has_values = self.holds(&self.read_host(host)?, host, from);
        self.change_host(host, |saved| {
            rename_version(saved, from, to);
            if has_values {
                replace_entry(saved, host, from, to);
            }
        })?;
        if has_values {
            self.replace_for_next_run(host, from, to);
        }
        Ok(())
    }

    pub fn forget(
        &self,
        host: &str,
        arrow: &str,
    ) -> crate::Result<()> {
        self.change_host(host, |saved| {
            saved.library.remove(arrow);
            saved.held.remove(arrow);
            let Some(removed) = saved.arrows.remove(arrow) else {
                return;
            };
            saved.discard(host, removed);
        })?;
        self.drop_for_next_run(|name| name.belongs_to(host, arrow));
        Ok(())
    }

    pub(super) fn fit(
        &self,
        host: &str,
        arrow: &str,
        variables: &[ArrowVariable],
    ) -> crate::Result<()> {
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
}
