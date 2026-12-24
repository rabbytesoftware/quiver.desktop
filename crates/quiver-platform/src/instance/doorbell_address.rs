use std::fs::canonicalize;
use std::path::{Path, PathBuf};

use sha2::{Digest as _, Sha256};

const BYTES_IN_A_NAME: usize = 8;

#[cfg(unix)]
pub fn doorbell_address(folder: &Path) -> Option<PathBuf> {
    let offered = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let user = unsafe { libc::geteuid() };
    let private = super::private_folder::private_folder(offered, &std::env::temp_dir(), user)?;
    Some(private.join(format!("quiver-{}.sock", name_of(folder))))
}

#[cfg(windows)]
pub fn doorbell_address(folder: &Path) -> Option<PathBuf> {
    let name = name_of(folder);
    Some(PathBuf::from(format!(r"\\.\pipe\quiver-desktop-{name}")))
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
    fn a_folder_has_one_address_however_it_is_written() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("data");
        std::fs::create_dir(&folder).unwrap();
        let address = doorbell_address(&folder);
        assert!(address.is_some());
        assert_eq!(doorbell_address(&home.path().join("data/../data")), address);
        assert_ne!(doorbell_address(home.path()), address);
    }
}
