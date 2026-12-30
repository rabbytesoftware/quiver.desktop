use std::fs::{symlink_metadata, DirBuilder};
use std::io::{self, ErrorKind};
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};

const ONLY_THE_OWNER: u32 = 0o700;
const ANYBODY_ELSE: u32 = 0o077;

#[derive(Debug)]
pub(super) struct PrivateFolder {
    offered: Option<PathBuf>,
    own: PathBuf,
    user: u32,
}

impl PrivateFolder {
    pub fn of_this_user() -> Self {
        let offered = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
        let user = unsafe { libc::geteuid() };
        Self::offered_or_in(offered, &std::env::temp_dir(), user)
    }

    fn offered_or_in(
        offered: Option<PathBuf>,
        shared: &Path,
        user: u32,
    ) -> Self {
        Self {
            offered: offered.filter(|folder| folder.is_absolute()),
            own: shared.join(format!("quiver-{user}")),
            user,
        }
    }

    pub fn make(&self) -> io::Result<()> {
        if self.path().is_ok() {
            return Ok(());
        }
        DirBuilder::new()
            .mode(ONLY_THE_OWNER)
            .create(&self.own)
            .or_else(|error| match error.kind() {
                ErrorKind::AlreadyExists => Ok(()),
                _ => Err(error),
            })?;
        self.look_at(&self.own)
    }

    pub fn path(&self) -> io::Result<PathBuf> {
        if let Some(offered) = &self.offered {
            if self.look_at(offered).is_ok() {
                return Ok(offered.clone());
            }
        }
        self.look_at(&self.own)?;
        Ok(self.own.clone())
    }

    fn look_at(
        &self,
        folder: &Path,
    ) -> io::Result<()> {
        let found = symlink_metadata(folder)?;
        let is_private =
            found.is_dir() && found.uid() == self.user && found.mode() & ANYBODY_ELSE == 0;
        if !is_private {
            let reason = format!("{} isn't private to this user", folder.display());
            return Err(io::Error::new(ErrorKind::PermissionDenied, reason));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{create_dir, set_permissions, write, Permissions};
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

    fn refused(folder: &PrivateFolder) -> [ErrorKind; 2] {
        [
            folder.make().unwrap_err().kind(),
            folder.path().unwrap_err().kind(),
        ]
    }

    #[test]
    fn the_folder_the_system_offers_is_taken_when_it_is_private() {
        let shared = tempfile::tempdir().unwrap();
        let user = me(shared.path());
        let own = shared.path().join(format!("quiver-{user}"));
        let private = with_rights(shared.path().join("private"), 0o700);
        let open = with_rights(shared.path().join("open"), 0o755);
        for (offered, wanted) in [
            (Some(private.clone()), &private),
            (Some(open), &own),
            (Some("relative".into()), &own),
            (None, &own),
        ] {
            let folder = PrivateFolder::offered_or_in(offered, shared.path(), user);
            folder.make().unwrap();
            assert_eq!(folder.path().unwrap(), *wanted);
        }
        let rights = symlink_metadata(own).unwrap().mode() & 0o777;
        assert_eq!(rights, ONLY_THE_OWNER);
    }

    #[test]
    fn to_ask_for_the_folder_does_not_make_it() {
        let shared = tempfile::tempdir().unwrap();
        let folder = PrivateFolder::offered_or_in(None, shared.path(), me(shared.path()));
        assert_eq!(folder.path().unwrap_err().kind(), ErrorKind::NotFound);
        assert_eq!(std::fs::read_dir(shared.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_folder_that_cannot_be_made_says_why() {
        let shared = tempfile::tempdir().unwrap();
        let file = shared.path().join("a file");
        write(&file, "").unwrap();
        let folder = PrivateFolder::offered_or_in(None, &file, me(shared.path()));
        assert_eq!(refused(&folder), [ErrorKind::NotADirectory; 2]);
    }

    #[test]
    fn a_folder_somebody_else_prepared_is_not_used() {
        let shared = tempfile::tempdir().unwrap();
        let user = me(shared.path());
        let elsewhere = with_rights(shared.path().join("elsewhere"), 0o700);
        symlink(elsewhere, shared.path().join(format!("quiver-{user}"))).unwrap();
        let linked = PrivateFolder::offered_or_in(None, shared.path(), user);
        assert_eq!(refused(&linked), [ErrorKind::PermissionDenied; 2]);

        let somebody = user + 1;
        with_rights(shared.path().join(format!("quiver-{somebody}")), 0o700);
        let not_theirs = PrivateFolder::offered_or_in(None, shared.path(), somebody);
        assert_eq!(refused(&not_theirs), [ErrorKind::PermissionDenied; 2]);
    }

    #[test]
    fn a_folder_others_may_enter_is_not_used() {
        let shared = tempfile::tempdir().unwrap();
        let user = me(shared.path());
        with_rights(shared.path().join(format!("quiver-{user}")), 0o755);
        let open = PrivateFolder::offered_or_in(None, shared.path(), user);
        assert_eq!(refused(&open), [ErrorKind::PermissionDenied; 2]);
    }
}
