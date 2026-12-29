use std::collections::HashSet;
use std::sync::MutexGuard;

use crate::domain::ArrowVariable;
use crate::saved_settings::writing::Writing;
use crate::saved_settings::{hold, SavedArrow, SavedHost, SavedSettings};

fn split_missing(
    saved: &mut SavedArrow,
    names: &HashSet<&str>,
) -> SavedArrow {
    saved.values.retain(|name, _| names.contains(name.as_str()));
    saved.not_saved.retain(|name| names.contains(name.as_str()));
    let (kept, dropped) = std::mem::take(&mut saved.accounts)
        .into_iter()
        .partition(|(name, _)| names.contains(name.as_str()));
    saved.accounts = kept;
    saved.switched = false;
    SavedArrow {
        accounts: dropped,
        ..SavedArrow::default()
    }
}

fn rename_version(
    saved: &mut SavedHost,
    from: &str,
    to: &str,
) {
    saved.switches.remove(from);
    saved.held.remove(from);
    saved.held.remove(to);
    if saved.library.remove(from) {
        saved.library.insert(to.into());
    }
}

fn carry_the_news(
    saved: &mut SavedHost,
    from: &str,
    to: &str,
) {
    let Some(left) = saved.arrows.remove(from) else {
        return;
    };
    saved.arrows.entry(to.into()).or_default().add_news(&left);
}

fn replace_entry(
    saved: &mut SavedHost,
    host: &str,
    from: &str,
    to: &str,
) {
    let mut arrow = saved.arrows.remove(from).unwrap_or_default();
    arrow.switched = true;
    let loser = saved.arrows.remove(to).unwrap_or_default();
    arrow.add_news(&loser);
    saved.arrows.insert(to.into(), arrow);
    saved.discard(host, loser);
}

impl SavedSettings {
    pub fn move_to(
        &self,
        host: &str,
        from: &str,
        to: &str,
    ) -> crate::Result<()> {
        let writing = hold(&self.writing);
        self.departures.count(host, from);
        self.change_if_listed(&writing, host, |saved, unsaved| {
            rename_version(saved, from, to);
            if !saved.has_values(unsaved, host, from) {
                return carry_the_news(saved, from, to);
            }
            replace_entry(saved, host, from, to);
            unsaved.carry(host, from, to);
        })
    }

    pub fn keep_when_taken_back(
        &self,
        host: &str,
        arrow: &str,
    ) {
        let name = (host.to_owned(), arrow.to_owned());
        hold(&self.writing).taken_back.insert(name);
    }

    pub fn was_not_taken_back(
        &self,
        host: &str,
        arrow: &str,
    ) {
        let name = (host.to_owned(), arrow.to_owned());
        hold(&self.writing).taken_back.remove(&name);
    }

    pub fn forget(
        &self,
        host: &str,
        arrow: &str,
    ) -> crate::Result<()> {
        let mut writing = hold(&self.writing);
        let name = (host.to_owned(), arrow.to_owned());
        if writing.taken_back.remove(&name) {
            return self.leave_library(&writing, host, arrow);
        }
        self.departures.count(host, arrow);
        self.change_if_listed(&writing, host, |saved, unsaved| {
            unsaved.forget(|name| name.belongs_to(host, arrow));
            saved.switches.remove(arrow);
            saved.library.remove(arrow);
            saved.held.remove(arrow);
            let Some(removed) = saved.arrows.remove(arrow) else {
                return;
            };
            saved.discard(host, removed);
        })
    }

    pub(in crate::saved_settings) fn leave_library(
        &self,
        writing: &MutexGuard<'_, Writing>,
        host: &str,
        arrow: &str,
    ) -> crate::Result<()> {
        self.change_if_listed(writing, host, |saved, _| {
            saved.library.remove(arrow);
        })
    }

    pub(in crate::saved_settings) fn fit(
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
            .collect::<HashSet<_>>();
        self.change(host, |saved, unsaved| {
            unsaved.forget(|name| {
                name.belongs_to(host, arrow) && !names.contains(name.variable.as_str())
            });
            let Some(kept) = saved.arrows.get_mut(arrow) else {
                return;
            };
            let dropped = split_missing(kept, &names);
            saved.discard(host, dropped);
        })?;
        drop(self.clean_up(host));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;
    use crate::domain::{ConsentPermission, VariableType};
    use crate::saved_settings::tests::rig::*;
    use crate::saved_settings::SaveOutcome;

    #[test]
    fn a_switch_moves_everything_and_drops_what_the_new_version_lacks() {
        let rig = rig();
        let old = variable("OLD", VariableType::String, None);
        let old_token = variable("OLD_TOKEN", VariableType::String, Some(true));
        rig.save(&port(), "1").unwrap();
        rig.save(&old, "x").unwrap();
        rig.save(&token(), "hunter2").unwrap();
        rig.save(&old_token, "y").unwrap();
        let account = rig.account(HOST, GAME).arrow;
        rig.saved
            .allow(HOST, GAME, "_execute", &port_permission())
            .unwrap();

        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        rig.saved.forget(HOST, GAME).unwrap();
        assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
        assert_eq!(
            rig.for_run(NIGHTLY, &[port(), token()]),
            Ok(values(&[("PORT", "1"), ("TOKEN", "hunter2")]))
        );
        assert_eq!(
            rig.saved.of(HOST, NIGHTLY),
            SavedArrow {
                values: values(&[("PORT", "1")]),
                accounts: values(&[("TOKEN", &account)]),
                allowed: BTreeMap::from([("_execute".into(), port_permission())]),
                not_saved: BTreeSet::new(),
                switched: false,
            }
        );
        assert_eq!(
            rig.kept_secrets(),
            BTreeMap::from([(secret(NIGHTLY, "TOKEN"), "hunter2".to_string())])
        );
    }

    #[test]
    fn a_switch_while_the_keychain_is_locked_loses_nothing() {
        let rig = rig();
        rig.save(&token(), "hunter2").unwrap();
        rig.secrets.refuse();
        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        rig.clean();
        rig.secrets.accept();
        let kept = BTreeMap::from([token_of(NIGHTLY, "hunter2")]);
        assert_eq!(rig.kept_secrets(), kept);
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
        assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
        assert_eq!(rig.kept_secrets().len(), 1);
        rig.secrets.accept();
        assert_eq!(rig.kept_secrets(), BTreeMap::new());
    }

    #[test]
    fn a_secret_the_loser_kept_for_its_next_run_goes_too() {
        let rig = rig();
        rig.fill(GAME, "one");
        rig.secrets.refuse();
        for variable in [token(), old_key()] {
            rig.save_on(HOST, NIGHTLY, &variable, "two").unwrap();
        }
        rig.secrets.accept();
        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        assert_eq!(
            rig.for_run(NIGHTLY, &[port(), token(), old_key()]),
            Ok(filled("one"))
        );
        assert!(!rig.saved.is_for_next_run(&secret(NIGHTLY, "TOKEN")));
        let left = BTreeMap::from([(secret(NIGHTLY, "TOKEN"), "one".to_string())]);
        assert_eq!(rig.kept_secrets(), left);
    }

    #[test]
    fn a_secret_of_the_loser_that_still_waits_for_its_new_account_goes_too() {
        let rig = rig();
        rig.fill(BETA, "two");
        rig.fill(GAME, "one");
        rig.saved.move_to(HOST, BETA, NIGHTLY).unwrap();
        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        assert_eq!(rig.held(NIGHTLY), filled("one"));
        let left = BTreeMap::from([(secret(NIGHTLY, "TOKEN"), "one".to_string())]);
        assert_eq!(rig.kept_secrets(), left);
    }

    #[test]
    fn a_version_without_values_replaces_nothing() {
        let rig = rig();
        rig.save(&port(), "1").unwrap();
        rig.save(&port(), "").unwrap();
        rig.fill(NIGHTLY, "two");
        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        assert_eq!(rig.held(NIGHTLY), filled("two"));
    }

    #[test]
    fn a_version_with_only_a_mark_replaces_nothing_and_gives_the_marks_that_are_news() {
        let rig = rig();
        let before = rig.fill_and_allow(NIGHTLY, "two");
        rig.mark(GAME, &["PORT", "TOKEN", "OLD_KEY"]);
        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        let with_the_news = SavedArrow {
            not_saved: ["OLD_KEY".into()].into(),
            ..before
        };
        assert_eq!(rig.saved.of(HOST, NIGHTLY), with_the_news);
        assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
        assert_eq!(rig.held(NIGHTLY), filled("two"));
        let left = BTreeMap::from([token_of(NIGHTLY, "two")]);
        assert_eq!(rig.kept_secrets(), left);
    }

    #[test]
    fn a_version_with_only_answers_replaces_nothing_and_gives_the_answers_that_are_news() {
        let rig = rig();
        let before = rig.fill_and_allow(NIGHTLY, "two");
        let answer = [ConsentPermission::default()];
        for method in ["_execute", "backup"] {
            rig.saved.allow(HOST, GAME, method, &answer).unwrap();
        }
        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        let mut with_the_news = before;
        with_the_news
            .allowed
            .insert("backup".into(), answer.to_vec());
        assert_eq!(rig.saved.of(HOST, NIGHTLY), with_the_news);
        assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
        assert_eq!(rig.held(NIGHTLY), filled("two"));
        let left = BTreeMap::from([token_of(NIGHTLY, "two")]);
        assert_eq!(rig.kept_secrets(), left);
    }

    #[test]
    fn a_version_that_is_replaced_keeps_the_marks_and_answers_that_the_new_one_lacks() {
        let rig = rig();
        let arriving = rig.fill_and_allow(GAME, "one");
        rig.fill(NIGHTLY, "two");
        rig.mark(NIGHTLY, &["PORT", "OLD_KEY"]);
        let answer = [ConsentPermission::default()];
        for method in ["_execute", "backup"] {
            rig.saved.allow(HOST, NIGHTLY, method, &answer).unwrap();
        }
        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        let mut expected = SavedArrow {
            not_saved: ["OLD_KEY".into()].into(),
            switched: true,
            ..arriving
        };
        expected.allowed.insert("backup".into(), answer.to_vec());
        assert_eq!(rig.saved.of(HOST, NIGHTLY), expected);
        assert_eq!(rig.held(NIGHTLY), filled("one"));
        let left = BTreeMap::from([token_of(NIGHTLY, "one")]);
        assert_eq!(rig.kept_secrets(), left);
    }

    #[test]
    fn a_secret_that_is_being_written_goes_with_a_switch() {
        let rig = rig();
        rig.fill(GAME, "one");
        let saved = rig.saved.clone();
        rig.secrets
            .before_next_use(move || saved.move_to(HOST, GAME, NIGHTLY).unwrap());
        assert_eq!(rig.save_token(GAME, "new"), SaveOutcome::Saved);
        assert_eq!(rig.held(NIGHTLY), filled("new"));
        assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
        let left = BTreeMap::from([token_of(NIGHTLY, "new")]);
        assert_eq!(rig.kept_secrets(), left);
    }

    #[test]
    fn a_secret_that_is_being_written_goes_with_a_removal() {
        let rig = rig();
        rig.fill(GAME, "one");
        let saved = rig.saved.clone();
        rig.secrets
            .before_next_use(move || saved.forget(HOST, GAME).unwrap());
        rig.save_token(GAME, "new");
        assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
        assert_eq!(rig.kept_secrets(), BTreeMap::new());
    }
}
