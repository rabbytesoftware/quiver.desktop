use std::path::Path;

use quiver_state::persistence::{KeyValueStore, RecoverableStore};

use super::backed_up_file::BackedUpFile;

pub struct LibraryFile {
    file: Result<BackedUpFile, String>,
}

impl LibraryFile {
    pub fn open(path: &Path) -> Self {
        Self {
            file: BackedUpFile::open(path),
        }
    }

    fn file(&self) -> Result<&BackedUpFile, String> {
        self.file.as_ref().map_err(Clone::clone)
    }
}

impl KeyValueStore for LibraryFile {
    fn get(
        &self,
        key: &str,
    ) -> Result<Option<String>, String> {
        let saved = self.file()?.get(key).map_err(|err| err.to_string())?;
        saved
            .map(serde_json::from_value)
            .transpose()
            .map_err(|err| err.to_string())
    }

    fn set(
        &self,
        key: &str,
        value: &str,
    ) -> Result<(), String> {
        self.file()?
            .write(key, Some(value.into()))
            .map_err(|err| err.to_string())
    }
}

impl RecoverableStore for LibraryFile {
    fn keys(&self) -> Result<Vec<String>, String> {
        self.file().map(BackedUpFile::hosts)
    }

    fn keep_spare(
        &self,
        key: &str,
    ) -> Result<(), String> {
        self.file()?.keep_spare(key).map_err(|err| err.to_string())
    }

    fn set_aside(
        &self,
        key: &str,
    ) -> Result<String, String> {
        self.file()?.set_aside(key).map_err(|err| err.to_string())
    }

    fn was_unreadable(&self) -> bool {
        self.file().map_or(true, BackedUpFile::was_unreadable)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use quiver_platform::LIBRARY_FILE;
    use quiver_state::library::LibraryStore;
    use serde_json::{json, Value};

    use super::*;

    const HOST: &str = "local";
    const REMOTE: &str = "home-lab";
    const BACKUP: &str = "library.backup.json";

    struct Rig {
        dir: tempfile::TempDir,
    }

    impl Rig {
        fn with_folders() -> Self {
            let rig = Self {
                dir: tempfile::tempdir().unwrap(),
            };
            for (host, folder) in [(HOST, "Games"), (REMOTE, "Tools")] {
                let library = rig.library(host);
                library.edit(|tree| tree.add_folder("folder-1", folder));
            }
            rig
        }

        fn path(
            &self,
            name: &str,
        ) -> PathBuf {
            self.dir.path().join(name)
        }

        fn write(
            &self,
            text: &[u8],
        ) {
            std::fs::write(self.path(LIBRARY_FILE), text).unwrap();
        }

        fn read(
            &self,
            name: &str,
        ) -> Value {
            serde_json::from_slice(&std::fs::read(self.path(name)).unwrap()).unwrap()
        }

        fn library(
            &self,
            host: &str,
        ) -> LibraryStore {
            let file = LibraryFile::open(&self.path(LIBRARY_FILE));
            let library = LibraryStore::new(Arc::new(file));
            library.enter(host);
            library
        }

        fn folders(
            &self,
            host: &str,
        ) -> Vec<String> {
            let tree = self.library(host).store().snapshot();
            tree.folders().map(|folder| folder.name.clone()).collect()
        }
    }

    #[test]
    fn a_file_that_cannot_be_read_is_kept_and_every_host_has_its_folders() {
        for broken in [&b"nope"[..], b"", b"[]", b"\xff\xfe\x00"] {
            let rig = Rig::with_folders();
            rig.write(broken);
            assert_eq!(rig.folders(HOST), ["Games"], "{broken:?}");
            assert_eq!(rig.folders(REMOTE), ["Tools"], "{broken:?}");
            let kept = std::fs::read(rig.path("library.json.unreadable-1")).unwrap();
            assert_eq!(kept, broken);
        }
    }

    #[test]
    fn a_file_that_is_gone_comes_back_from_its_last_readable_form() {
        let rig = Rig::with_folders();
        std::fs::remove_file(rig.path(LIBRARY_FILE)).unwrap();
        assert_eq!(rig.folders(HOST), ["Games"]);
        assert_eq!(rig.folders(REMOTE), ["Tools"]);
    }

    #[test]
    fn a_library_that_cannot_be_read_is_kept_and_its_last_readable_form_is_used() {
        for broken in [json!("{not a tree"), json!({"nodes": 7})] {
            let rig = Rig::with_folders();
            let mut file = rig.read(LIBRARY_FILE);
            file[HOST] = broken.clone();
            rig.write(file.to_string().as_bytes());
            assert_eq!(rig.folders(HOST), ["Games"], "{broken}");
            assert_eq!(rig.folders(REMOTE), ["Tools"], "{broken}");
            assert_eq!(rig.read(LIBRARY_FILE)["local.unreadable-1"], broken);
        }
    }

    #[test]
    fn an_old_tree_leaves_the_backup_of_every_host_at_the_next_start() {
        let rig = Rig::with_folders();
        let old = std::fs::read(rig.path(BACKUP)).unwrap();
        for host in [HOST, REMOTE] {
            let library = rig.library(host);
            library.edit(|tree| tree.add_folder("folder-2", "Films"));
        }
        std::fs::write(rig.path(BACKUP), old).unwrap();
        rig.library(HOST);
        assert_eq!(rig.read(BACKUP), rig.read(LIBRARY_FILE));
        rig.write(b"nope");
        assert_eq!(rig.folders(REMOTE), ["Films", "Tools"]);
    }

    #[test]
    fn a_host_that_is_missing_in_a_readable_file_stays_away() {
        let rig = Rig::with_folders();
        let mut file = rig.read(LIBRARY_FILE);
        file.as_object_mut().unwrap().remove(HOST).unwrap();
        rig.write(file.to_string().as_bytes());
        assert_eq!(rig.folders(HOST), [""; 0]);
        assert_eq!(rig.folders(REMOTE), ["Tools"]);
    }

    #[test]
    fn a_library_that_cannot_be_set_aside_stays_as_it_is() {
        let rig = Rig::with_folders();
        let mut file = rig.read(LIBRARY_FILE);
        file[HOST] = json!({"nodes": 7});
        rig.write(file.to_string().as_bytes());
        std::fs::create_dir(rig.path("library.json.tmp")).unwrap();
        let library = rig.library(HOST);
        library.edit(|tree| tree.add_folder("folder-1", "Films"));
        assert_eq!(rig.read(LIBRARY_FILE), file);
        std::fs::remove_dir(rig.path("library.json.tmp")).unwrap();
        assert_eq!(rig.folders(HOST), ["Games"]);
    }

    #[test]
    fn an_edit_that_did_not_reach_the_disk_counts_as_unsaved() {
        let rig = Rig::with_folders();
        let library = rig.library(HOST);
        std::fs::create_dir(rig.path("library.json.tmp")).unwrap();
        library.edit(|tree| tree.add_folder("folder-2", "Films"));
        assert_eq!(library.unsaved_edits().snapshot(), 1);
        std::fs::remove_dir(rig.path("library.json.tmp")).unwrap();
        library.edit(|tree| tree.add_folder("folder-3", "Music"));
        assert_eq!(library.unsaved_edits().snapshot(), 1);
        assert_eq!(rig.folders(HOST), ["Music", "Films", "Games"]);
    }

    #[test]
    fn a_library_without_a_readable_form_starts_empty_and_is_saved_again() {
        let rig = Rig::with_folders();
        rig.write(b"nope");
        std::fs::write(rig.path(BACKUP), "nope").unwrap();
        assert_eq!(rig.folders(HOST), [""; 0]);
        let library = rig.library(HOST);
        library.edit(|tree| tree.add_folder("folder-1", "Films"));
        assert_eq!(rig.folders(HOST), ["Films"]);
        assert!(rig.path("library.backup.json.unreadable-1").exists());
    }
}
