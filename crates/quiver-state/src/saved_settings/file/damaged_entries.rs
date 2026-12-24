use super::hosts::parse;
use crate::saved_settings::SavedSettings;

impl SavedSettings {
    pub(in crate::saved_settings) fn set_damaged_entries_aside(&self) {
        for host in self.hosts() {
            if let Err(err) = self.make_readable(&host) {
                log::error!("saved settings: {host} stays as it is: {err}");
            }
        }
    }

    fn make_readable(
        &self,
        host: &str,
    ) -> Result<(), String> {
        while let Some(value) = self.file.read(host)? {
            let Err(damage) = parse(&value) else {
                return self.file.write(host, value);
            };
            self.unreadable.set(true);
            let aside = self.file.set_aside(host)?;
            log::error!("saved settings: {host} is kept as {aside}: {damage}");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::{json, Value};

    use crate::saved_settings::tests::rig::*;
    use crate::saved_settings::{SaveOutcome, SavedArrow, SavedHost};

    const REMOTE: &str = "remote";
    const KEPT: &str = "local.unreadable-1";

    fn damaged() -> Value {
        json!({"arrows": {GAME: {"values": {"PORT": 1}}}})
    }

    fn restarted_with(entry: Value) -> Rig {
        let rig = rig();
        rig.file.lock().insert(HOST.into(), entry);
        rig.restarted()
    }

    #[test]
    fn a_damaged_entry_is_kept_and_the_host_starts_with_nothing_saved() {
        for entry in [damaged(), json!("broken"), json!(null), json!({})] {
            let rig = restarted_with(entry.clone());
            assert!(rig.saved.unreadable().snapshot());
            assert_eq!(rig.saved.read_host(HOST), Ok(SavedHost::default()));
            assert_eq!(rig.held(GAME), values(&[]));
            assert_eq!(rig.save(&port(), "1"), Ok(SaveOutcome::Saved));
            assert_eq!(rig.save_token(GAME, "one"), SaveOutcome::Saved);
            assert_eq!(rig.held(GAME), filled("one"));
            assert_eq!(rig.file.lock()[KEPT], entry);
        }
    }

    #[test]
    fn a_connection_with_a_damaged_entry_can_be_removed() {
        let rig = restarted_with(damaged());
        rig.saved.begin_removal(HOST).unwrap();
        rig.saved.forget_host(HOST).unwrap();
        rig.clean();
        let left = BTreeMap::from([(KEPT.to_string(), damaged())]);
        assert_eq!(*rig.file.lock(), left);
    }

    #[test]
    fn what_is_kept_is_no_host() {
        let rig = restarted_with(damaged());
        rig.save_on(REMOTE, GAME, &port(), "1").unwrap();
        let before = rig.file.lock().clone();
        let rig = rig.restarted();
        assert_eq!(rig.saved.hosts(), [REMOTE]);
        assert!(!rig.saved.unreadable().snapshot());
        rig.saved.end_removals(&library(&[REMOTE]));
        rig.clean();
        assert_eq!(*rig.file.lock(), before);
    }

    #[test]
    fn a_damaged_entry_leaves_the_others_as_they_are() {
        let rig = rig();
        rig.save_on(REMOTE, GAME, &port(), "1").unwrap();
        rig.file.lock().insert(HOST.into(), damaged());
        let expected = SavedArrow {
            values: values(&[("PORT", "1")]),
            ..SavedArrow::default()
        };
        assert_eq!(rig.restarted().saved.of(REMOTE, GAME), expected);
    }
}
