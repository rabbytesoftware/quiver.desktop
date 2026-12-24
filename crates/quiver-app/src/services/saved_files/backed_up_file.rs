use std::io;
use std::path::{Path, PathBuf};

use quiver_platform::{Result, SettingsStore};
use quiver_state::persistence::original_name;
use serde_json::Value;

use super::aside::{files_set_aside, open_or_set_aside, set_key_aside};
use super::found::Found;

const BACKUP: &str = "backup.json";

pub(super) struct BackedUpFile {
    file: SettingsStore,
    backup: Option<SettingsStore>,
    was_unreadable: bool,
}

fn backup_of(path: &Path) -> PathBuf {
    path.with_extension(BACKUP)
}

fn put(
    store: &SettingsStore,
    host: &str,
    value: Option<Value>,
) -> Result<()> {
    store.update(|entries| match value {
        Some(value) => drop(entries.insert(host.into(), value)),
        None => drop(entries.remove(host)),
    })
}

fn renew(
    backup: &SettingsStore,
    file: &SettingsStore,
) -> Result<()> {
    let mut found = file.entries();
    found.retain(|host, _| original_name(host).is_none());
    backup.update(|spares| {
        spares.retain(|host, _| found.contains_key(host));
        for (host, value) in found {
            spares.entry(host).or_insert(value);
        }
    })
}

impl BackedUpFile {
    pub(super) fn open(path: &Path) -> std::result::Result<Self, String> {
        let (file, found) = open_or_set_aside(path)?;
        let backup = open_or_set_aside(&backup_of(path));
        if found == Found::Readable {
            return Ok(Self::beside(file, backup.map(|(backup, _)| backup)));
        }
        let (backup, spare) = backup?;
        let restored = Self::restored(file, backup).map_err(|err| err.to_string())?;
        Ok(Self {
            was_unreadable: [found, spare].contains(&Found::Damaged),
            ..restored
        })
    }

    fn beside(
        file: SettingsStore,
        backup: std::result::Result<SettingsStore, String>,
    ) -> Self {
        let name = file.path().display();
        let backup = backup
            .inspect_err(|err| log::error!("{name} has no backup: {err}"))
            .ok();
        if let Some(Err(err)) = backup.as_ref().map(|backup| renew(backup, &file)) {
            log::error!("the backup of {name} is not up to date: {err}");
        }
        Self {
            file,
            backup,
            was_unreadable: false,
        }
    }

    fn restored(
        file: SettingsStore,
        backup: SettingsStore,
    ) -> Result<Self> {
        file.update(|entries| *entries = backup.entries())?;
        Ok(Self {
            file,
            backup: Some(backup),
            was_unreadable: false,
        })
    }

    pub(super) fn was_unreadable(&self) -> bool {
        self.was_unreadable
    }

    pub(super) fn hosts(&self) -> Vec<String> {
        self.file.keys()
    }

    pub(super) fn get(
        &self,
        host: &str,
    ) -> Result<Option<Value>> {
        self.file.get(host)
    }

    fn put_in_backup(
        &self,
        host: &str,
        value: Option<Value>,
    ) -> Result<()> {
        self.backup
            .as_ref()
            .map_or(Ok(()), |backup| put(backup, host, value))
    }

    pub(super) fn keep_spare(
        &self,
        host: &str,
    ) -> Result<()> {
        self.put_in_backup(host, self.get(host)?)
    }

    fn undo_backup(
        &self,
        host: &str,
    ) {
        if let Err(err) = self.keep_spare(host) {
            log::error!("the backup has what was not saved for {host}: {err}");
        }
    }

    pub(super) fn write(
        &self,
        host: &str,
        value: Option<Value>,
    ) -> Result<()> {
        self.put_in_backup(host, value.clone())?;
        put(&self.file, host, value).inspect_err(|_| self.undo_backup(host))
    }

    fn spare_for(
        &self,
        host: &str,
    ) -> Result<Option<Value>> {
        let Some(backup) = &self.backup else {
            return Ok(None);
        };
        let broken = self.get(host)?;
        let spare = backup.get(host)?;
        Ok(spare.filter(|spare| Some(spare) != broken.as_ref()))
    }

    pub(super) fn set_aside(
        &self,
        host: &str,
    ) -> Result<String> {
        let aside = set_key_aside(&self.file, host, self.spare_for(host)?)?;
        self.put_in_backup(host, None)?;
        Ok(aside)
    }

    pub(super) fn kept_copies(&self) -> io::Result<Vec<String>> {
        let path = self.file.path();
        let entries = self.file.entries().into_iter();
        let kept = entries.filter(|(name, _)| original_name(name).is_some());
        let mut copies: Vec<String> = kept.map(|(_, entry)| entry.to_string()).collect();
        copies.extend(files_set_aside(path)?);
        copies.extend(files_set_aside(&backup_of(path))?);
        Ok(copies)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const HOST: &str = "local";
    const REMOTE: &str = "home-lab";

    struct Rig {
        dir: tempfile::TempDir,
    }

    impl Rig {
        fn new() -> Self {
            Self {
                dir: tempfile::tempdir().unwrap(),
            }
        }

        fn with_one_host() -> Self {
            let rig = Self::new();
            rig.write("s.json", &json!({HOST: 1}));
            rig.open().unwrap();
            rig
        }

        fn path(
            &self,
            name: &str,
        ) -> PathBuf {
            self.dir.path().join(name)
        }

        fn open(&self) -> std::result::Result<BackedUpFile, String> {
            BackedUpFile::open(&self.path("s.json"))
        }

        fn write(
            &self,
            name: &str,
            value: &Value,
        ) {
            std::fs::write(self.path(name), value.to_string()).unwrap();
        }

        fn read(
            &self,
            name: &str,
        ) -> Value {
            serde_json::from_slice(&std::fs::read(self.path(name)).unwrap()).unwrap()
        }

        fn after_the_file_broke(&self) -> Value {
            std::fs::write(self.path("s.json"), "nope").unwrap();
            serde_json::to_value(self.open().unwrap().file.entries()).unwrap()
        }
    }

    #[test]
    fn a_save_that_fails_never_comes_back() {
        for before in [json!({}), json!({HOST: 1})] {
            for value in [Some(json!(2)), None] {
                let rig = Rig::new();
                rig.write("s.json", &before);
                let file = rig.open().unwrap();
                std::fs::create_dir(rig.path("s.json.tmp")).unwrap();
                let is_a_change = file.get(HOST).unwrap() != value;
                assert_eq!(file.write(HOST, value).is_err(), is_a_change);
                std::fs::remove_dir(rig.path("s.json.tmp")).unwrap();
                assert_eq!(rig.read("s.json"), before);
                assert_eq!(rig.after_the_file_broke(), before);
            }
        }
    }

    #[test]
    fn a_first_save_that_fails_never_comes_back() {
        let rig = Rig::new();
        let file = rig.open().unwrap();
        std::fs::create_dir(rig.path("s.json.tmp")).unwrap();
        assert!(file.write(HOST, Some(json!(1))).is_err());
        std::fs::remove_dir(rig.path("s.json.tmp")).unwrap();
        assert_eq!(rig.open().unwrap().get(HOST).unwrap(), None);
    }

    #[test]
    fn a_save_whose_backup_fails_changes_nothing() {
        let rig = Rig::with_one_host();
        let file = rig.open().unwrap();
        std::fs::create_dir(rig.path("s.backup.json.tmp")).unwrap();
        assert!(file.write(HOST, Some(json!(2))).is_err());
        for name in ["s.json", "s.backup.json"] {
            assert_eq!(rig.read(name), json!({HOST: 1}), "{name}");
        }
    }

    #[test]
    fn a_host_that_was_taken_out_does_not_come_back() {
        let rig = Rig::with_one_host();
        rig.open().unwrap().write(HOST, None).unwrap();
        assert_eq!(rig.read("s.json"), json!({}));
        assert_eq!(rig.after_the_file_broke(), json!({}));
    }

    #[test]
    fn a_readable_file_takes_nothing_from_its_backup() {
        let rig = Rig::with_one_host();
        rig.write("s.backup.json", &json!({HOST: 1, REMOTE: 2}));
        assert!(!rig.open().unwrap().was_unreadable());
        for name in ["s.json", "s.backup.json"] {
            assert_eq!(rig.read(name), json!({HOST: 1}), "{name}");
        }
    }

    #[test]
    fn a_damaged_backup_is_kept_and_written_anew() {
        let rig = Rig::with_one_host();
        std::fs::write(rig.path("s.backup.json"), "nope").unwrap();
        let file = rig.open().unwrap();
        assert_eq!(file.get(HOST).unwrap(), Some(json!(1)));
        assert!(!file.was_unreadable());
        assert_eq!(rig.read("s.backup.json"), json!({HOST: 1}));
        let kept = std::fs::read(rig.path("s.backup.json.unreadable-1")).unwrap();
        assert_eq!(kept, b"nope");
    }

    #[test]
    fn a_file_that_is_gone_is_unreadable_only_when_its_backup_is_damaged() {
        for (backup, is_unreadable) in [("nope", true), ("{}", false)] {
            let rig = Rig::with_one_host();
            std::fs::remove_file(rig.path("s.json")).unwrap();
            std::fs::write(rig.path("s.backup.json"), backup).unwrap();
            assert_eq!(rig.open().unwrap().was_unreadable(), is_unreadable);
            assert!(!rig.open().unwrap().was_unreadable());
        }
        assert!(!Rig::new().open().unwrap().was_unreadable());
    }

    #[test]
    fn a_backup_that_cannot_be_opened_stops_only_a_file_that_needs_it() {
        let rig = Rig::with_one_host();
        std::fs::remove_file(rig.path("s.backup.json")).unwrap();
        std::fs::create_dir(rig.path("s.backup.json")).unwrap();
        let file = rig.open().unwrap();
        file.write(HOST, Some(json!(2))).unwrap();
        assert_eq!(rig.read("s.json"), json!({HOST: 2}));
        std::fs::write(rig.path("s.json"), "nope").unwrap();
        assert!(rig.open().is_err());
        assert!(!rig.path("s.json").exists());
    }

    #[test]
    fn an_entry_whose_spare_is_damaged_too_is_kept_once() {
        let rig = Rig::with_one_host();
        let file = rig.open().unwrap();
        assert_eq!(file.set_aside(HOST).unwrap(), "local.unreadable-1");
        assert_eq!(file.get(HOST).unwrap(), None);
        assert_eq!(rig.read("s.json"), json!({"local.unreadable-1": 1}));
        rig.open().unwrap();
        assert_eq!(rig.read("s.backup.json"), json!({}));
    }

    #[cfg(unix)]
    #[test]
    fn a_damaged_file_that_nobody_may_read_leaves_its_backup_as_it_is() {
        use std::os::unix::fs::PermissionsExt;
        let rig = Rig::with_one_host();
        std::fs::write(rig.path("s.json"), "nope").unwrap();
        let for_nobody = std::fs::Permissions::from_mode(0o000);
        std::fs::set_permissions(rig.path("s.json"), for_nobody).unwrap();
        assert!(rig.open().unwrap().was_unreadable());
        for name in ["s.json", "s.backup.json"] {
            assert_eq!(rig.read(name), json!({HOST: 1}), "{name}");
        }
        let kept = std::fs::read(rig.path("s.json.unreadable-1")).unwrap();
        assert_eq!(kept, b"nope");
    }

    #[cfg(unix)]
    #[test]
    fn the_file_its_backup_and_what_is_kept_are_for_their_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let rig = Rig::with_one_host();
        let for_everybody = std::fs::Permissions::from_mode(0o644);
        std::fs::set_permissions(rig.path("s.json"), for_everybody).unwrap();
        rig.after_the_file_broke();
        for name in ["s.json", "s.backup.json", "s.json.unreadable-1"] {
            let mode = std::fs::metadata(rig.path(name)).unwrap().permissions();
            assert_eq!(mode.mode() & 0o777, 0o600, "{name}");
        }
    }
}
