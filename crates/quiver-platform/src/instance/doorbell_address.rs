use std::fs::canonicalize;
use std::io;
use std::path::{Path, PathBuf};

use sha2::{Digest as _, Sha256};

#[cfg(unix)]
use super::private_folder::PrivateFolder;

const BYTES_IN_A_NAME: usize = 8;

#[cfg(unix)]
pub fn make_doorbell_folder() -> io::Result<()> {
    PrivateFolder::of_this_user().make()
}

#[cfg(unix)]
pub fn doorbell_address(folder: &Path) -> io::Result<PathBuf> {
    let private = PrivateFolder::of_this_user().path()?;
    Ok(private.join(format!("quiver-{}.sock", name_of(folder))))
}

#[cfg(windows)]
pub fn doorbell_address(folder: &Path) -> io::Result<PathBuf> {
    let name = name_of(folder);
    Ok(PathBuf::from(format!(r"\\.\pipe\quiver-desktop-{name}")))
}

fn name_of(folder: &Path) -> String {
    let folder = canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
    Sha256::digest(folder.as_os_str().as_encoded_bytes())
        .iter()
        .take(BYTES_IN_A_NAME)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_has_one_name_however_it_is_written() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("data");
        std::fs::create_dir(&folder).unwrap();
        let name = name_of(&folder);
        assert_eq!(name.len(), 2 * BYTES_IN_A_NAME);
        assert_eq!(name_of(&home.path().join("data/../data")), name);
        assert_ne!(name_of(home.path()), name);
    }
}
