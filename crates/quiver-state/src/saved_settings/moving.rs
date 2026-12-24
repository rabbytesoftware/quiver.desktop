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
    let Some(loser) = saved.arrows.insert(to.into(), arrow) else {
        return;
    };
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::domain::VariableType;
    use crate::saved_settings::tests::rig::*;

    #[test]
    fn a_switch_moves_everything_and_drops_what_the_new_version_lacks() {
        let rig = rig();
        let old = variable("OLD", VariableType::String, None);
        let old_token = variable("OLD_TOKEN", VariableType::String, Some(true));
        rig.save(&port(), "1").unwrap();
        rig.save(&old, "x").unwrap();
        rig.save(&token(), "hunter2").unwrap();
        rig.save(&old_token, "y").unwrap();
        rig.saved
            .allow(HOST, GAME, "_execute", &port_permission())
            .unwrap();

        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        rig.saved.forget(HOST, GAME).unwrap();
        rig.saved.settle(HOST);
        assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
        assert_eq!(
            rig.for_run(NIGHTLY, &[port(), token()]),
            Ok(values(&[("PORT", "1"), ("TOKEN", "hunter2")]))
        );
        assert_eq!(
            rig.saved.of(HOST, NIGHTLY),
            SavedArrow {
                values: values(&[("PORT", "1")]),
                keychain: values(&[("TOKEN", NIGHTLY)]),
                allowed: BTreeMap::from([("_execute".into(), port_permission())]),
                switched: false,
            }
        );
        assert_eq!(
            rig.secrets.all(),
            BTreeMap::from([(secret(NIGHTLY, "TOKEN"), "hunter2".to_string())])
        );
    }

    #[test]
    fn a_switch_while_the_keychain_is_locked_catches_up_later() {
        let rig = rig();
        rig.save(&token(), "hunter2").unwrap();
        rig.secrets.refuse();
        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        rig.saved.settle(HOST);
        assert_eq!(
            rig.saved.of(HOST, NIGHTLY).keychain,
            values(&[("TOKEN", GAME)])
        );
        rig.secrets.accept();
        rig.saved.settle(HOST);
        assert_eq!(
            rig.secrets.all(),
            BTreeMap::from([(secret(NIGHTLY, "TOKEN"), "hunter2".to_string())])
        );
    }

    #[test]
    fn a_value_kept_for_the_next_run_follows_a_switch() {
        let rig = rig();
        rig.secrets.refuse();
        rig.save(&token(), "hunter2").unwrap();
        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        assert_eq!(
            rig.for_run(NIGHTLY, &[token()]),
            Ok(values(&[("TOKEN", "hunter2")]))
        );
    }

    #[test]
    fn leaving_the_library_deletes_all_of_it_and_retries_a_refused_keychain() {
        let rig = rig();
        rig.save(&port(), "1").unwrap();
        rig.save(&token(), "hunter2").unwrap();
        rig.secrets.refuse();
        rig.saved.forget(HOST, GAME).unwrap();
        rig.saved.settle(HOST);
        assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
        assert_eq!(rig.secrets.all().len(), 1);
        rig.secrets.accept();
        rig.saved.settle(HOST);
        assert_eq!(rig.secrets.all(), BTreeMap::new());
    }

    #[test]
    fn a_secret_the_loser_kept_for_its_next_run_goes_too() {
        let rig = rig();
        rig.fill(GAME, "one");
        rig.secrets.refuse();
        for variable in [token(), old_key()] {
            rig.saved.save(HOST, NIGHTLY, &variable, "two").unwrap();
        }
        rig.secrets.accept();
        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        rig.saved.settle(HOST);
        assert_eq!(
            rig.for_run(NIGHTLY, &[port(), token(), old_key()]),
            Ok(filled("one"))
        );
        assert!(!rig.saved.is_for_next_run(&secret(NIGHTLY, "TOKEN")));
        let left = BTreeMap::from([(secret(NIGHTLY, "TOKEN"), "one".to_string())]);
        assert_eq!(rig.secrets.all(), left);
    }

    #[test]
    fn a_secret_of_the_loser_that_still_waits_for_its_new_account_goes_too() {
        let rig = rig();
        rig.fill(BETA, "two");
        rig.fill(GAME, "one");
        rig.saved.move_to(HOST, BETA, NIGHTLY).unwrap();
        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        rig.saved.settle(HOST);
        assert_eq!(rig.held(NIGHTLY), filled("one"));
        let left = BTreeMap::from([(secret(NIGHTLY, "TOKEN"), "one".to_string())]);
        assert_eq!(rig.secrets.all(), left);
    }

    #[test]
    fn a_version_without_values_replaces_nothing() {
        let rig = rig();
        rig.save(&port(), "1").unwrap();
        rig.save(&port(), "").unwrap();
        rig.fill(NIGHTLY, "two");
        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        rig.saved.settle(HOST);
        assert_eq!(rig.held(NIGHTLY), filled("two"));
    }
}
