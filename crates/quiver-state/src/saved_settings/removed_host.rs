use std::collections::BTreeSet;
use std::sync::MutexGuard;

use super::writing::Writing;
use super::{hold, SavedHost, SavedSettings};

fn only_what_is_to_delete(
    saved: &mut SavedHost,
    host: &str,
) {
    let gone = std::mem::take(saved);
    saved.to_delete = gone.to_delete;
    for arrow in gone.arrows.into_values() {
        saved.discard(host, arrow);
    }
}

impl SavedSettings {
    pub fn begin_removal(
        &self,
        host: &str,
    ) -> crate::Result<()> {
        let mut writing = hold(&self.writing);
        self.apply(&writing, host, |saved| saved.being_removed = true)?;
        writing.removals_under_way.insert(host.into());
        Ok(())
    }

    fn keep(
        &self,
        writing: &mut MutexGuard<'_, Writing>,
        host: &str,
    ) -> crate::Result<()> {
        writing.removals_under_way.remove(host);
        self.apply(writing, host, |saved| saved.being_removed = false)
    }

    fn drop_host(
        &self,
        writing: &mut MutexGuard<'_, Writing>,
        host: &str,
    ) -> crate::Result<()> {
        writing.removals_under_way.remove(host);
        writing.removed_hosts.insert(host.into());
        self.drop_for_next_run(|name| name.host == host);
        self.apply(writing, host, |saved| only_what_is_to_delete(saved, host))
    }

    pub fn cancel_removal(
        &self,
        host: &str,
    ) -> crate::Result<()> {
        self.keep(&mut hold(&self.writing), host)
    }

    pub fn forget_host(
        &self,
        host: &str,
    ) -> crate::Result<()> {
        self.drop_host(&mut hold(&self.writing), host)
    }

    fn end_removal(
        &self,
        host: &str,
        listed: &BTreeSet<String>,
    ) -> crate::Result<()> {
        let mut writing = hold(&self.writing);
        let is_under_way = writing.removals_under_way.contains(host);
        if is_under_way || !self.read_host(host)?.being_removed {
            return Ok(());
        }
        match listed.contains(host) {
            true => self.keep(&mut writing, host),
            false => self.drop_host(&mut writing, host),
        }
    }

    pub fn end_removals(
        &self,
        listed: &BTreeSet<String>,
    ) {
        let hosts = self.file.hosts().unwrap_or_else(|err| {
            log::warn!("saved settings: {err}");
            Vec::new()
        });
        for host in hosts {
            if let Err(err) = self.end_removal(&host, listed) {
                log::error!("saved settings: the removal of {host} did not end: {err}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use super::*;
    use crate::saved_settings::tests::rig::*;
    use crate::saved_settings::{SaveOutcome, SecretName};
    use crate::Error;

    const REMOTE: &str = "remote";

    fn fill_remote(rig: &Rig) {
        for (variable, value) in [(port(), "1"), (token(), "one")] {
            rig.saved.save(REMOTE, GAME, &variable, value).unwrap();
        }
        rig.saved
            .allow(REMOTE, GAME, "_execute", &port_permission())
            .unwrap();
        rig.saved
            .keep_library(REMOTE, &library(&[GAME]), &[])
            .unwrap();
    }

    fn remote_token() -> SecretName {
        SecretName::new(REMOTE, GAME, "TOKEN")
    }

    fn assert_only_local_is_left(rig: &Rig) {
        assert_eq!(rig.file.lock().keys().collect::<Vec<_>>(), [HOST]);
        let left = BTreeMap::from([token_of(GAME, "two")]);
        assert_eq!(rig.secrets.all(), left);
        assert_eq!(rig.held(GAME), filled("two"));
        assert!(rig.saved.store().read(BTreeMap::is_empty));
    }

    #[test]
    fn everything_of_a_removed_host_goes_and_nothing_of_another() {
        let rig = rig();
        rig.fill(GAME, "two");
        fill_remote(&rig);
        rig.secrets.refuse();
        let kept = rig.saved.save(REMOTE, NIGHTLY, &token(), "in memory");
        assert_eq!(kept, Ok(SaveOutcome::ForNextRun));
        rig.secrets.accept();
        rig.saved.forget_host(REMOTE).unwrap();
        rig.saved.settle(REMOTE);
        assert_only_local_is_left(&rig);
    }

    #[test]
    fn a_secret_that_could_not_be_deleted_is_tried_again_after_a_restart() {
        let rig = rig();
        rig.fill(GAME, "two");
        fill_remote(&rig);
        rig.secrets.damage(&remote_token());
        rig.saved.forget_host(REMOTE).unwrap();
        rig.saved.settle(REMOTE);
        let waiting = SavedHost {
            to_delete: [remote_token()].into(),
            ..SavedHost::default()
        };
        assert_eq!(rig.saved.read_host(REMOTE), Ok(waiting));
        rig.secrets.accept();
        connect(&restart(&rig), &[HOST]);
        assert_only_local_is_left(&rig);
    }

    #[test]
    fn a_host_removed_while_its_secret_is_written_leaves_nothing() {
        for refuses in [false, true] {
            let rig = rig();
            rig.fill(GAME, "two");
            fill_remote(&rig);
            let (saved, secrets) = (rig.saved.clone(), rig.secrets.clone());
            rig.secrets.before_next_use(move || {
                saved.forget_host(REMOTE).unwrap();
                if refuses {
                    secrets.refuse();
                }
            });
            let answer = rig.saved.save(REMOTE, NIGHTLY, &token(), "new");
            assert_eq!(answer, Err(Error::HostChanged));
            rig.secrets.accept();
            rig.saved.settle(REMOTE);
            assert_only_local_is_left(&rig);
        }
    }

    #[test]
    fn a_host_removed_while_a_secret_moves_leaves_nothing() {
        let rig = rig();
        rig.fill(GAME, "two");
        fill_remote(&rig);
        rig.saved.move_to(REMOTE, GAME, NIGHTLY).unwrap();
        let saved = rig.saved.clone();
        rig.secrets
            .before_next_use(move || saved.forget_host(REMOTE).unwrap());
        rig.saved.settle(REMOTE);
        assert_only_local_is_left(&rig);
    }

    #[test]
    fn nothing_is_saved_for_a_host_that_was_removed() {
        let rig = rig();
        rig.fill(GAME, "two");
        fill_remote(&rig);
        rig.saved.forget_host(REMOTE).unwrap();
        rig.saved.settle(REMOTE);
        rig.secrets.refuse();
        for variable in [port(), token()] {
            let answer = rig.saved.save(REMOTE, GAME, &variable, "1");
            assert_eq!(answer, Err(Error::HostChanged));
        }
        rig.secrets.accept();
        assert_only_local_is_left(&rig);
    }

    fn restart(rig: &Rig) -> SavedSettings {
        SavedSettings::new(Arc::new(rig.file.clone()), Arc::new(rig.secrets.clone()))
    }

    fn connect(
        saved: &SavedSettings,
        listed: &[&str],
    ) {
        saved.end_removals(&library(listed));
        saved.settle_every_host();
    }

    #[test]
    fn a_removal_that_quiver_closed_in_ends_at_the_next_connect() {
        let steps: [fn(&SavedSettings); 2] = [
            |saved| saved.begin_removal(REMOTE).unwrap(),
            |saved| {
                saved.begin_removal(REMOTE).unwrap();
                saved.forget_host(REMOTE).unwrap();
            },
        ];
        for closed_after in steps {
            let rig = rig();
            rig.fill(GAME, "two");
            fill_remote(&rig);
            closed_after(&rig.saved);
            connect(&restart(&rig), &[HOST]);
            assert_only_local_is_left(&rig);
        }
    }

    #[test]
    fn a_removal_that_closed_before_the_connection_went_keeps_everything() {
        let rig = rig();
        rig.fill(GAME, "two");
        fill_remote(&rig);
        let before = (rig.file.lock().clone(), rig.secrets.all());
        rig.saved.begin_removal(REMOTE).unwrap();
        let saved = restart(&rig);
        connect(&saved, &[HOST, REMOTE]);
        assert_eq!((rig.file.lock().clone(), rig.secrets.all()), before);
        connect(&saved, &[HOST]);
        assert_eq!((rig.file.lock().clone(), rig.secrets.all()), before);
    }

    #[test]
    fn a_host_missing_from_a_damaged_list_keeps_everything() {
        let rig = rig();
        fill_remote(&rig);
        let before = (rig.file.lock().clone(), rig.secrets.all());
        connect(&restart(&rig), &[]);
        assert_eq!((rig.file.lock().clone(), rig.secrets.all()), before);
    }

    #[test]
    fn a_connect_leaves_a_removal_that_is_under_way_alone() {
        let rig = rig();
        fill_remote(&rig);
        rig.saved.begin_removal(REMOTE).unwrap();
        let before = rig.file.lock().clone();
        for listed in [&[REMOTE] as &[&str], &[]] {
            connect(&rig.saved, listed);
            assert_eq!(*rig.file.lock(), before);
        }
    }
}
