use std::fs::{symlink_metadata, DirBuilder};
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};

const ONLY_THE_OWNER: u32 = 0o700;
const ANYBODY_ELSE: u32 = 0o077;

pub(super) fn private_folder(
    offered: Option<PathBuf>,
    shared: &Path,
    user: u32,
) -> Option<PathBuf> {
    offered
        .filter(|folder| folder.is_absolute() && is_private(folder, user))
        .or_else(|| own_folder_in(shared, user))
}

fn own_folder_in(
    shared: &Path,
    user: u32,
) -> Option<PathBuf> {
    let folder = shared.join(format!("quiver-{user}"));
    DirBuilder::new().mode(ONLY_THE_OWNER).create(&folder).ok();
    is_private(&folder, user).then_some(folder)
}

fn is_private(
    folder: &Path,
    user: u32,
) -> bool {
    symlink_metadata(folder).is_ok_and(|found| {
        found.is_dir() && found.uid() == user && found.mode() & ANYBODY_ELSE == 0
    })
}

#[cfg(test)]
mod tests {
    use std::fs::{create_dir, set_permissions, Permissions};
    use std::os::unix::fs::{symlink, PermissionsExt as _};

    use super::*;

    fn me(folder: &Path) -> u32 {
        symlink_metadata(folder).unwrap().uid()
    }

    fn with_rights(
        folder: PathBuf,
        rights: u32,
    ) -> PathBuf {
        create_dir(&folder).unwrap();
        set_permissions(&folder, Permissions::from_mode(rights)).unwrap();
        folder
    }

    #[test]
    fn the_folder_the_system_offers_is_taken_when_it_is_private() {
        let shared = tempfile::tempdir().unwrap();
        let user = me(shared.path());
        let own = shared.path().join(format!("quiver-{user}"));
        let private = with_rights(shared.path().join("private"), 0o700);
        let open = with_rights(shared.path().join("open"), 0o755);

        let taken = |offered| private_folder(offered, shared.path(), user);
        assert_eq!(taken(Some(private.clone())), Some(private));
        assert_eq!(taken(Some(open)), Some(own.clone()));
        assert_eq!(taken(Some("relative".into())), Some(own.clone()));
        assert_eq!(taken(None), Some(own.clone()));
        assert_eq!(
            symlink_metadata(own).unwrap().mode() & 0o777,
            ONLY_THE_OWNER
        );
    }

    #[test]
    fn a_folder_somebody_else_prepared_is_not_used() {
        let shared = tempfile::tempdir().unwrap();
        let user = me(shared.path());
        let elsewhere = with_rights(shared.path().join("elsewhere"), 0o700);
        symlink(elsewhere, shared.path().join(format!("quiver-{user}"))).unwrap();
        assert_eq!(private_folder(None, shared.path(), user), None);

        let somebody = user + 1;
        with_rights(shared.path().join(format!("quiver-{somebody}")), 0o700);
        assert_eq!(private_folder(None, shared.path(), somebody), None);
    }

    #[test]
    fn a_folder_others_may_enter_is_not_used() {
        let shared = tempfile::tempdir().unwrap();
        let user = me(shared.path());
        with_rights(shared.path().join(format!("quiver-{user}")), 0o755);
        assert_eq!(private_folder(None, shared.path(), user), None);
    }
}
