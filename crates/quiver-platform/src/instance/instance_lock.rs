use std::fs::{create_dir_all, File, TryLockError};
use std::io;
use std::path::Path;

const LOCK_FILE: &str = "instance.lock";

#[derive(Debug)]
pub struct InstanceLock {
    _held: File,
}

impl InstanceLock {
    pub fn take(folder: &Path) -> io::Result<Option<Self>> {
        create_dir_all(folder)?;
        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(folder.join(LOCK_FILE))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(Self { _held: file })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_holds_a_folder_until_it_lets_go() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("not yet there");
        let first = InstanceLock::take(&folder).unwrap();
        assert!(first.is_some());
        assert!(InstanceLock::take(&folder).unwrap().is_none());

        drop(first);
        assert!(InstanceLock::take(&folder).unwrap().is_some());
    }

    #[test]
    fn two_folders_are_held_side_by_side() {
        let (one, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let _first = InstanceLock::take(one.path()).unwrap().unwrap();
        assert!(InstanceLock::take(other.path()).unwrap().is_some());
    }

    #[test]
    fn a_folder_that_cannot_be_is_an_error_and_not_another_quiver() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("a file");
        std::fs::write(&file, "").unwrap();
        assert!(InstanceLock::take(&file).is_err());
    }
}
