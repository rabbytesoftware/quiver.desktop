use std::fs::{DirBuilder, File, OpenOptions};
use std::io;
use std::path::Path;

#[cfg(unix)]
const FOLDER_OF_THE_ACCOUNT: u32 = 0o700;
#[cfg(unix)]
const FILE_OF_THE_ACCOUNT: u32 = 0o600;

pub(super) fn make_folder(folder: &Path) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, FOLDER_OF_THE_ACCOUNT);
    builder.create(folder)
}

#[cfg(unix)]
pub(super) fn open(file: &Path) -> io::Result<File> {
    use std::fs::Permissions;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let opened = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(FILE_OF_THE_ACCOUNT)
        .open(file)?;
    opened.set_permissions(Permissions::from_mode(FILE_OF_THE_ACCOUNT))?;
    Ok(opened)
}

#[cfg(not(unix))]
pub(super) fn open(file: &Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(file)
}

#[cfg(all(test, unix))]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    const RIGHTS: u32 = 0o777;

    fn rights(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & RIGHTS
    }

    #[test]
    fn only_the_person_s_account_can_read_it() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("state/quiver");
        let file = folder.join("quiver.log");
        make_folder(&folder).unwrap();
        open(&file).unwrap();
        assert_eq!((rights(&folder), rights(&file)), (0o700, 0o600));
    }

    #[test]
    fn a_file_others_could_read_is_closed_to_them() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("quiver.log");
        fs::write(&file, "old").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        open(&file).unwrap();
        assert_eq!(rights(&file), 0o600);
    }
}
