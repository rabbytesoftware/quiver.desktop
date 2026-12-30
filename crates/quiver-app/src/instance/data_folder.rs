use std::io::ErrorKind;
use std::path::Path;

use quiver_state::first_launch::DataFolder;

pub(super) fn look_into(folder: &Path) -> DataFolder {
    let first = std::fs::read_dir(folder).map(|mut files| files.next());
    match first {
        Ok(None) => DataFolder::New,
        Err(error) if error.kind() == ErrorKind::NotFound => DataFolder::New,
        Ok(Some(_)) => DataFolder::InUse,
        Err(error) => {
            log::warn!("{} cannot be read: {error}", folder.display());
            DataFolder::InUse
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_new_until_something_is_in_it() {
        let folder = tempfile::tempdir().unwrap();
        let missing = folder.path().join("missing");
        assert_eq!(look_into(&missing), DataFolder::New);
        assert_eq!(look_into(folder.path()), DataFolder::New);
        std::fs::write(folder.path().join("state.json"), "{}").unwrap();
        assert_eq!(look_into(folder.path()), DataFolder::InUse);
    }
}
