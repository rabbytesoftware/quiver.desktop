use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

#[cfg(unix)]
const OWNER_ONLY: u32 = 0o600;

#[cfg(unix)]
pub fn keep_private(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(OWNER_ONLY))
}

#[cfg(not(unix))]
pub fn keep_private(_: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(unix)]
fn make_private(options: &mut OpenOptions) {
    use std::os::unix::fs::OpenOptionsExt;
    options.mode(OWNER_ONLY);
}

#[cfg(not(unix))]
fn make_private(_: &mut OpenOptions) {}

fn remove_old(path: &Path) -> io::Result<()> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

pub(crate) fn create_private(path: &Path) -> io::Result<File> {
    remove_old(path)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    make_private(&mut options);
    options.open(path)
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    const FOR_EVERYBODY: u32 = 0o644;

    fn mode_of(path: &Path) -> u32 {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    fn write_for_everybody(path: &Path) {
        std::fs::write(path, "old").unwrap();
        let everybody = std::fs::Permissions::from_mode(FOR_EVERYBODY);
        std::fs::set_permissions(path, everybody).unwrap();
    }

    #[test]
    fn a_new_file_is_for_its_owner_only_also_when_an_old_one_was_not() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.json.tmp");
        write_for_everybody(&path);
        drop(create_private(&path).unwrap());
        assert_eq!(mode_of(&path), OWNER_ONLY);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
    }

    #[test]
    fn a_file_that_is_there_can_be_kept_for_its_owner() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.json");
        write_for_everybody(&path);
        keep_private(&path).unwrap();
        assert_eq!(mode_of(&path), OWNER_ONLY);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "old");
    }
}
