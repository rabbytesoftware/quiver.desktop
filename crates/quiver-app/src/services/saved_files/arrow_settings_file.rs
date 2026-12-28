use std::path::Path;

use quiver_state::saved_settings::SettingsFile;
use serde_json::Value;

use super::backed_up_file::BackedUpFile;
use super::saved_file::SavedFile;

pub struct ArrowSettingsFile {
    file: SavedFile,
}

impl ArrowSettingsFile {
    pub fn open(path: &Path) -> Self {
        Self {
            file: SavedFile::open(path),
        }
    }
}

impl SettingsFile for ArrowSettingsFile {
    fn hosts(&self) -> Result<Vec<String>, String> {
        self.file.hosts()
    }

    fn read(
        &self,
        host: &str,
    ) -> Result<Option<Value>, String> {
        self.file.with(|file| file.get(host))
    }

    fn write(
        &self,
        host: &str,
        value: Value,
    ) -> Result<(), String> {
        self.file.with(|file| file.write(host, Some(value)))
    }

    fn remove(
        &self,
        host: &str,
    ) -> Result<(), String> {
        self.file.with(|file| file.write(host, None))
    }

    fn keep_spare(
        &self,
        host: &str,
    ) -> Result<(), String> {
        self.file.with(|file| file.keep_spare(host))
    }

    fn set_aside(
        &self,
        host: &str,
    ) -> Result<String, String> {
        self.file.with(|file| file.set_aside(host))
    }

    fn kept_copies(&self) -> Result<Vec<String>, String> {
        self.file.with(BackedUpFile::kept_copies)
    }

    fn was_unreadable(&self) -> bool {
        self.file.was_unreadable()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::Arc;

    use quiver_platform::ARROW_SETTINGS_FILE;
    use quiver_state::connection::FakeBackend;
    use quiver_state::domain::{ArrowVariable, ConsentPermission, VariableType};
    use quiver_state::remote::{flows, ConnectionOutcome};
    use quiver_state::saved_settings::{MemorySecrets, SaveOutcome, SavedSettings, UnsavedValues};
    use serde_json::json;

    use super::*;

    const HOST: &str = "home-lab";
    const GAME: &str = "game@stable";
    const BACKUP: &str = "arrow-settings.backup.json";
    const KEPT: &str = "arrow-settings.json.unreadable-1";
    const EMPTY: &[u8] = b"";

    struct Rig {
        dir: tempfile::TempDir,
        secrets: MemorySecrets,
    }

    fn variable(
        name: &str,
        sensitive: bool,
    ) -> ArrowVariable {
        ArrowVariable {
            name: name.into(),
            description: String::new(),
            var_type: VariableType::String,
            default: None,
            values: None,
            min: None,
            max: None,
            sensitive: Some(sensitive),
        }
    }

    fn port() -> ArrowVariable {
        variable("PORT", false)
    }

    fn token() -> ArrowVariable {
        variable("TOKEN", true)
    }

    fn filled(password: &str) -> BTreeMap<String, String> {
        let pairs = [("PORT", "1"), ("TOKEN", password)];
        pairs
            .map(|(name, value)| (name.into(), value.into()))
            .into()
    }

    fn as_utf16(bytes: &[u8]) -> Vec<u8> {
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        let units = std::iter::once('\u{feff}').chain(text.chars());
        let units: Vec<u16> = String::from_iter(units).encode_utf16().collect();
        units.into_iter().flat_map(u16::to_le_bytes).collect()
    }

    async fn fill(
        saved: &SavedSettings,
        password: &str,
    ) {
        for (variable, value) in [(port(), "1"), (token(), password)] {
            let answer = saved.start_saving(HOST, GAME).save(&variable, value).await;
            assert_eq!(answer, Ok(SaveOutcome::Saved));
        }
    }

    async fn for_run(saved: &SavedSettings) -> BTreeMap<String, String> {
        let variables = [port(), token()];
        saved.values_for_run(HOST, GAME, &variables).await.unwrap()
    }

    async fn until_nothing_is_written(saved: &SavedSettings) {
        let mut changes = saved.store().subscribe();
        while !saved.store().read(UnsavedValues::is_empty) {
            changes.changed().await.unwrap();
        }
        saved.clean_up(HOST).await.unwrap();
    }

    impl Rig {
        fn new() -> Self {
            Self {
                dir: tempfile::tempdir().unwrap(),
                secrets: MemorySecrets::default(),
            }
        }

        async fn filled(password: &str) -> Self {
            let rig = Self::new();
            fill(&rig.start(), password).await;
            rig
        }

        fn path(
            &self,
            name: &str,
        ) -> PathBuf {
            self.dir.path().join(name)
        }

        fn read(
            &self,
            name: &str,
        ) -> Vec<u8> {
            std::fs::read(self.path(name)).unwrap()
        }

        fn write(
            &self,
            name: &str,
            bytes: &[u8],
        ) {
            std::fs::write(self.path(name), bytes).unwrap();
        }

        fn has(
            &self,
            name: &str,
            text: &str,
        ) -> bool {
            String::from_utf8(self.read(name)).unwrap().contains(text)
        }

        fn start(&self) -> SavedSettings {
            let file = ArrowSettingsFile::open(&self.path(ARROW_SETTINGS_FILE));
            SavedSettings::new(Arc::new(file), Arc::new(self.secrets.clone()))
        }

        fn passwords(&self) -> Vec<String> {
            self.secrets.all().into_values().collect()
        }

        async fn assert_a_start_a_save_and_the_removal_work(&self) {
            let saved = self.start();
            assert_eq!(for_run(&saved).await, BTreeMap::new());
            fill(&saved, "two").await;
            assert_eq!(for_run(&saved).await, filled("two"));
            let saved = self.start();
            assert_eq!(for_run(&saved).await, filled("two"));
            let removed = flows::remove(&FakeBackend::new(), &saved, HOST).await;
            assert_eq!(removed, ConnectionOutcome::Removed);
            saved.clean_up(HOST).await.unwrap();
            assert_eq!(self.passwords(), [""; 0]);
            assert_eq!(for_run(&self.start()).await, BTreeMap::new());
        }
    }

    #[tokio::test]
    async fn a_broken_file_stops_nothing_and_is_kept() {
        for broken in [
            EMPTY,
            b" \n",
            b"nope",
            b"[]",
            b"{\"home-lab\": {",
            b"\xff\xfe\x00",
        ] {
            let rig = Rig::new();
            rig.write(ARROW_SETTINGS_FILE, broken);
            rig.assert_a_start_a_save_and_the_removal_work().await;
            assert_eq!(rig.read(KEPT), broken);
        }
    }

    #[tokio::test]
    async fn a_damaged_entry_stops_nothing_and_is_kept() {
        for damaged in [json!("broken"), json!({"arrows": 7}), json!(null)] {
            let rig = Rig::new();
            let file = json!({HOST: damaged}).to_string();
            rig.write(ARROW_SETTINGS_FILE, file.as_bytes());
            rig.assert_a_start_a_save_and_the_removal_work().await;
            let left: Value = serde_json::from_slice(&rig.read(ARROW_SETTINGS_FILE)).unwrap();
            assert_eq!(left, json!({"home-lab.unreadable-1": damaged}));
        }
    }

    #[tokio::test]
    async fn the_last_readable_form_takes_the_place_of_what_is_damaged() {
        for damaged in ["nope", "{\"home-lab\": 7}"] {
            let rig = Rig::filled("one").await;
            for _ in 0..2 {
                rig.write(ARROW_SETTINGS_FILE, damaged.as_bytes());
                let saved = rig.start();
                assert!(saved.unreadable().snapshot());
                assert_eq!(for_run(&saved).await, filled("one"));
            }
            assert!(!rig.start().unreadable().snapshot());
        }
    }

    #[tokio::test]
    async fn a_backup_that_got_more_than_the_file_goes_back_at_the_next_start() {
        let rig = Rig::filled("one").await;
        let before = rig.read(ARROW_SETTINGS_FILE);
        let answer = [ConsentPermission::default()];
        rig.start().allow(HOST, GAME, "_execute", &answer).unwrap();
        rig.write(ARROW_SETTINGS_FILE, &before);
        assert_ne!(rig.read(BACKUP), before);
        rig.start();
        assert_eq!(rig.read(BACKUP), before);
        assert_eq!(rig.read(ARROW_SETTINGS_FILE), before);
    }

    #[tokio::test]
    async fn a_damaged_entry_that_cannot_be_set_aside_is_never_written_over() {
        let rig = Rig::new();
        let damaged = json!({HOST: "broken"}).to_string();
        rig.write(ARROW_SETTINGS_FILE, damaged.as_bytes());
        std::fs::create_dir(rig.path("arrow-settings.json.tmp")).unwrap();
        let saved = rig.start();
        std::fs::remove_dir(rig.path("arrow-settings.json.tmp")).unwrap();
        assert!(saved
            .start_saving(HOST, GAME)
            .save(&port(), "1")
            .await
            .is_err());
        let removed = flows::remove(&FakeBackend::new(), &saved, HOST).await;
        assert!(matches!(removed, ConnectionOutcome::RemoveFailed(_)));
        assert_eq!(rig.read(ARROW_SETTINGS_FILE), damaged.as_bytes());
    }

    #[tokio::test]
    async fn a_file_that_cannot_be_opened_stays_where_it_is() {
        let rig = Rig::new();
        std::fs::create_dir(rig.path(ARROW_SETTINGS_FILE)).unwrap();
        let saved = rig.start();
        assert!(saved.unreadable().snapshot());
        assert!(saved
            .start_saving(HOST, GAME)
            .save(&port(), "1")
            .await
            .is_err());
        assert!(rig.path(ARROW_SETTINGS_FILE).is_dir());
        assert!(!rig.path(KEPT).exists());
    }

    #[tokio::test]
    async fn a_secret_that_a_kept_file_names_is_never_deleted() {
        let as_it_was = |bytes: &[u8]| bytes.to_vec();
        for encode in [&as_it_was as &dyn Fn(&[u8]) -> Vec<u8>, &as_utf16] {
            let rig = Rig::filled("one").await;
            let mut damaged = rig.read(ARROW_SETTINGS_FILE);
            damaged.pop();
            rig.write(ARROW_SETTINGS_FILE, &encode(&damaged));
            let saved = rig.start();
            fill(&saved, "two").await;
            saved.clean_up(HOST).await.unwrap();
            let mut left = rig.passwords();
            left.sort();
            assert_eq!(left, ["one", "two"]);
            std::fs::remove_file(rig.path(KEPT)).unwrap();
            saved.clean_up(HOST).await.unwrap();
            assert_eq!(rig.passwords(), ["two"]);
        }
    }

    async fn with_a_value_that_became_sensitive() -> Rig {
        let rig = Rig::new();
        let saved = rig.start();
        for (name, value) in [("PORT", "1"), ("TOKEN", "hunter2")] {
            let ordinary = variable(name, false);
            saved
                .start_saving(HOST, GAME)
                .save(&ordinary, value)
                .await
                .unwrap();
        }
        for name in [ARROW_SETTINGS_FILE, BACKUP] {
            assert!(rig.has(name, "hunter2"), "{name}");
        }
        rig
    }

    async fn assert_the_next_run_moves_it(rig: &Rig) {
        let saved = rig.start();
        assert_eq!(for_run(&saved).await, filled("hunter2"));
        until_nothing_is_written(&saved).await;
        for name in [ARROW_SETTINGS_FILE, BACKUP] {
            assert!(!rig.has(name, "hunter2"), "{name}");
        }
        assert_eq!(rig.passwords(), ["hunter2"]);
        assert_eq!(for_run(&rig.start()).await, filled("hunter2"));
    }

    #[tokio::test]
    async fn a_value_that_moved_to_the_keychain_is_in_neither_file() {
        let rig = with_a_value_that_became_sensitive().await;
        assert_the_next_run_moves_it(&rig).await;
    }

    #[tokio::test]
    async fn a_value_is_in_neither_file_when_quiver_closed_between_the_two_writes() {
        let rig = with_a_value_that_became_sensitive().await;
        let (file, before) = (rig.path(ARROW_SETTINGS_FILE), rig.path("before"));
        let kept = before.clone();
        rig.secrets
            .before_next_use(move || assert!(std::fs::copy(file, kept).is_ok()));
        let saved = rig.start();
        for_run(&saved).await;
        until_nothing_is_written(&saved).await;
        std::fs::copy(before, rig.path(ARROW_SETTINGS_FILE)).unwrap();
        assert!(rig.has(ARROW_SETTINGS_FILE, "hunter2"));
        assert!(!rig.has(BACKUP, "hunter2"));
        assert_the_next_run_moves_it(&rig).await;
    }

    #[tokio::test]
    async fn an_answer_whose_save_failed_never_comes_back() {
        let rig = Rig::filled("one").await;
        let saved = rig.start();
        let answer = [ConsentPermission::default()];
        std::fs::create_dir(rig.path("arrow-settings.json.tmp")).unwrap();
        assert!(saved.allow(HOST, GAME, "_execute", &answer).is_err());
        std::fs::remove_dir(rig.path("arrow-settings.json.tmp")).unwrap();
        for damaged in [None, Some("nope")] {
            if let Some(damaged) = damaged {
                rig.write(ARROW_SETTINGS_FILE, damaged.as_bytes());
            }
            assert!(!rig.start().has_allowed(HOST, GAME), "{damaged:?}");
        }
    }
}
