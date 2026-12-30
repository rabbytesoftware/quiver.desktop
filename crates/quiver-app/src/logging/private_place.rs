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

pub(super) fn open(file: &Path) -> io::Result<File> {
    let opened = open_what_is_there(file)?;
    if !opened.metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    close_to_others(&opened)?;
    Ok(opened)
}

#[cfg(unix)]
fn open_what_is_there(file: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    OpenOptions::new()
        .create(true)
        .append(true)
        .mode(FILE_OF_THE_ACCOUNT)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(file)
}

#[cfg(not(unix))]
fn open_what_is_there(file: &Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(file)
}

#[cfg(unix)]
fn close_to_others(file: &File) -> io::Result<()> {
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;
    file.set_permissions(Permissions::from_mode(FILE_OF_THE_ACCOUNT))
}

#[cfg(not(unix))]
fn close_to_others(_: &File) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
#[cfg(unix)]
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

    #[test]
    fn a_link_to_a_file_is_left_alone() {
        let home = tempfile::tempdir().unwrap();
        let (theirs, file) = (home.path().join("theirs"), home.path().join("quiver.log"));
        fs::write(&theirs, "old").unwrap();
        fs::set_permissions(&theirs, fs::Permissions::from_mode(0o644)).unwrap();
        std::os::unix::fs::symlink(&theirs, &file).unwrap();
        assert!(open(&file).is_err());
        assert_eq!(rights(&theirs), 0o644);
    }

    #[test]
    fn a_pipe_is_left_alone_and_nobody_waits_for_it() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("quiver.log");
        let made = std::process::Command::new("mkfifo")
            .args(["-m", "644"])
            .arg(&file)
            .status();
        assert!(made.unwrap().success());
        assert!(open(&file).is_err());
        let _reader = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&file)
            .unwrap();
        assert!(open(&file).is_err());
        assert_eq!(rights(&file), 0o644);
    }
}
