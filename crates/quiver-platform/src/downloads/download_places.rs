use std::collections::HashMap;
use std::fs::{create_dir_all, remove_file, rename};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use super::download_name::{units, DownloadName};
use super::download_place::DownloadPlace;
use super::free_space::free_space;
use super::promised_name::PromisedName;
use crate::paths::Os;

const FOLDER: &str = "Downloads";
const UNFINISHED: &str = ".part";
const LEAST_FREE: u64 = 1_000_000_000;
const LONGEST_PATH_ON_WINDOWS: usize = 260;
const SEPARATOR_AND_END: usize = 2;

pub struct DownloadPlaces {
    folder: PathBuf,
    promised: HashMap<String, PromisedName>,
    os: Os,
    free_space: fn(&Path) -> io::Result<u64>,
}

impl DownloadPlaces {
    pub fn of_this_person() -> Option<Self> {
        dirs::download_dir()
            .or_else(|| dirs::home_dir().map(|home| home.join(FOLDER)))
            .map(Self::inside)
    }

    pub fn inside(folder: PathBuf) -> Self {
        Self {
            folder,
            promised: HashMap::new(),
            os: Os::current(),
            free_space,
        }
    }

    #[must_use]
    pub fn file_name(suggested: &str) -> String {
        DownloadName::of(suggested, Os::current())
            .first(usize::MAX)
            .unwrap_or_default()
    }

    pub fn promise(
        &mut self,
        suggested: &str,
    ) -> io::Result<DownloadPlace> {
        create_dir_all(&self.folder)?;
        let first = PromisedName::first(DownloadName::of(suggested, self.os));
        let (name, promised) = self.free_name(first)?;
        if (self.free_space)(&self.folder)? < LEAST_FREE {
            return Err(ErrorKind::StorageFull.into());
        }
        self.promised.insert(name.to_lowercase(), promised);
        Ok(DownloadPlace {
            written: self.folder.join(self.while_written(&name)),
            file: self.folder.join(name),
        })
    }

    pub fn keep(
        &mut self,
        place: &DownloadPlace,
    ) -> io::Result<PathBuf> {
        let kept = self.finish(place);
        self.release(place);
        kept
    }

    pub fn discard(
        &mut self,
        place: &DownloadPlace,
    ) -> io::Result<()> {
        self.release(place);
        if place.written == place.file {
            return Ok(());
        }
        remove_file(&place.written).or_else(|error| match error.kind() {
            ErrorKind::NotFound => Ok(()),
            _ => Err(error),
        })
    }

    fn finish(
        &self,
        place: &DownloadPlace,
    ) -> io::Result<PathBuf> {
        place.written.symlink_metadata()?;
        #[cfg(not(target_os = "linux"))]
        if let Err(error) = super::web_mark::mark_as_from_the_web(&place.written) {
            log::warn!("a download isn't marked as coming from the web: {error}");
        }
        if place.written == place.file {
            return Ok(place.file.clone());
        }
        let file = self.file_for(place)?;
        rename(&place.written, &file)?;
        Ok(file)
    }

    fn file_for(
        &self,
        place: &DownloadPlace,
    ) -> io::Result<PathBuf> {
        if !is_on_the_disk(&place.file)? {
            return Ok(place.file.clone());
        }
        let promised = self
            .promised
            .get(&name_of(&place.file).to_lowercase())
            .ok_or(ErrorKind::NotFound)?;
        let (name, _) = self.free_name(promised.next())?;
        Ok(self.folder.join(name))
    }

    fn release(
        &mut self,
        place: &DownloadPlace,
    ) {
        self.promised.remove(&name_of(&place.file).to_lowercase());
    }

    fn free_name(
        &self,
        first: PromisedName,
    ) -> io::Result<(String, PromisedName)> {
        let room = self.room_for_a_name();
        let mut tried = first;
        loop {
            let name = tried.within(room).ok_or(ErrorKind::InvalidFilename)?;
            if self.is_free(&name)? {
                return Ok((name, tried));
            }
            tried = tried.next();
        }
    }

    fn room_for_a_name(&self) -> usize {
        if self.os != Os::Windows {
            return usize::MAX;
        }
        let used = units(&self.folder.to_string_lossy()) + SEPARATOR_AND_END;
        LONGEST_PATH_ON_WINDOWS.saturating_sub(used)
    }

    fn while_written(
        &self,
        name: &str,
    ) -> String {
        if self.os == Os::Windows {
            return name.to_owned();
        }
        format!("{name}{UNFINISHED}")
    }

    fn is_free(
        &self,
        name: &str,
    ) -> io::Result<bool> {
        let is_taken = self.promised.contains_key(&name.to_lowercase())
            || is_on_the_disk(&self.folder.join(name))?
            || is_on_the_disk(&self.folder.join(self.while_written(name)))?;
        Ok(!is_taken)
    }
}

fn name_of(file: &Path) -> String {
    let name = file.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

fn is_on_the_disk(file: &Path) -> io::Result<bool> {
    match file.symlink_metadata() {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{read_to_string, write};

    use super::*;

    fn on(
        os: Os,
        folder: &Path,
    ) -> DownloadPlaces {
        DownloadPlaces {
            os,
            ..DownloadPlaces::inside(folder.to_owned())
        }
    }

    fn names_in(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| name_of(&entry.unwrap().path()))
            .collect();
        names.sort_unstable();
        names
    }

    #[test]
    fn a_download_never_goes_over_a_file_or_another_download() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("Downloads");
        let mut places = on(Os::Linux, &folder);
        let mut next = |suggested| places.promise(suggested).unwrap().file;
        assert_eq!(next("a.txt"), folder.join("a.txt"));
        assert_eq!(next("A.txt"), folder.join("A (1).txt"));

        write(folder.join("b.txt"), "kept").unwrap();
        assert_eq!(next("b.txt"), folder.join("b (1).txt"));
        assert_eq!(next("b.txt"), folder.join("b (2).txt"));

        write(folder.join("c.txt.part"), "left behind").unwrap();
        assert_eq!(next("c.txt"), folder.join("c (1).txt"));
    }

    #[test]
    fn a_download_stays_in_its_folder() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("Downloads");
        let mut places = on(Os::Linux, &folder);
        for suggested in ["../a.txt", "/etc/passwd", "..", "C:\\a.txt", "a/../../b"] {
            let DownloadPlace { written, file } = places.promise(suggested).unwrap();
            assert_eq!(written.parent(), Some(folder.as_path()), "{suggested}");
            assert_eq!(file.parent(), Some(folder.as_path()), "{suggested}");
        }
    }

    #[test]
    fn a_file_has_its_name_only_once_it_is_whole_and_windows_sees_to_that_itself() {
        for os in [Os::Linux, Os::MacOs] {
            let home = tempfile::tempdir().unwrap();
            let folder = home.path();
            let mut places = on(os, folder);
            let place = places.promise("a.txt").unwrap();
            write(&place.written, "text").unwrap();
            assert_eq!(names_in(folder), ["a.txt.part"]);
            assert_eq!(places.keep(&place).unwrap(), folder.join("a.txt"));
            assert_eq!(names_in(folder), ["a.txt"]);
        }
        let home = tempfile::tempdir().unwrap();
        let place = on(Os::Windows, home.path()).promise("a.txt").unwrap();
        assert_eq!(place.written, place.file);
    }

    #[test]
    fn a_name_is_free_again_when_its_download_ends_well_or_badly() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path();
        let mut places = on(Os::Linux, folder);
        let place = places.promise("a.txt").unwrap();
        write(&place.written, "half").unwrap();
        places.discard(&place).unwrap();
        assert_eq!(names_in(folder), Vec::<String>::new());
        assert_eq!(places.promise("a.txt").unwrap(), place);

        assert!(places.keep(&place).is_err());
        assert_eq!(places.promise("a.txt").unwrap(), place);
        write(&place.written, "whole").unwrap();
        places.keep(&place).unwrap();
        remove_file(folder.join("a.txt")).unwrap();
        assert_eq!(places.promise("a.txt").unwrap(), place);
    }

    #[test]
    fn a_name_somebody_took_meanwhile_is_left_to_them() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path();
        let mut places = on(Os::Linux, folder);
        let place = places.promise("a.txt").unwrap();
        write(&place.written, "new").unwrap();
        write(folder.join("a.txt"), "somebody's").unwrap();
        assert_eq!(places.keep(&place).unwrap(), folder.join("a (1).txt"));
        assert_eq!(read_to_string(folder.join("a.txt")).unwrap(), "somebody's");
        assert_eq!(read_to_string(folder.join("a (1).txt")).unwrap(), "new");
    }

    #[test]
    fn a_numbered_name_somebody_took_meanwhile_becomes_the_next_number() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path();
        let mut places = on(Os::Linux, folder);
        write(folder.join("a.txt"), "first").unwrap();
        for (suggested, taken, wanted) in [
            ("a.txt", "a (1).txt", "a (2).txt"),
            ("b (1).txt", "b (1).txt", "b (1) (1).txt"),
        ] {
            let place = places.promise(suggested).unwrap();
            assert_eq!(place.file, folder.join(taken));
            write(&place.written, "new").unwrap();
            write(&place.file, "somebody's").unwrap();
            assert_eq!(places.keep(&place).unwrap(), folder.join(wanted));
        }
    }

    #[test]
    fn less_than_a_gigabyte_is_a_full_disk() {
        let home = tempfile::tempdir().unwrap();
        let with = |free_space| DownloadPlaces {
            free_space,
            ..on(Os::Linux, home.path())
        };
        let full = with(|_| Ok(LEAST_FREE - 1)).promise("a.txt");
        assert_eq!(full.unwrap_err().kind(), ErrorKind::StorageFull);
        let unknown = with(|_| Err(ErrorKind::PermissionDenied.into())).promise("a.txt");
        assert_eq!(unknown.unwrap_err().kind(), ErrorKind::PermissionDenied);
        assert!(with(|_| Ok(LEAST_FREE)).promise("a.txt").is_ok());
    }

    #[test]
    fn a_whole_path_on_windows_has_at_most_260_characters() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("ñ".repeat(100));
        let long = format!("{}.json", "a".repeat(200));
        let mut places = on(Os::Windows, &folder);
        for ending in ["a.json", "a (1).json"] {
            let file = places.promise(&long).unwrap().file;
            let path = file.to_string_lossy().into_owned();
            assert_eq!(units(&path) + 1, LONGEST_PATH_ON_WINDOWS);
            assert!(path.ends_with(ending), "{path}");
            write(file, "").unwrap();
        }
        let deep = folder.join("b".repeat(200));
        let refused = on(Os::Windows, &deep).promise("a.json");
        assert_eq!(refused.unwrap_err().kind(), ErrorKind::InvalidFilename);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_nowhere_is_taken_too() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path();
        std::os::unix::fs::symlink(folder.join("gone"), folder.join("a.txt")).unwrap();
        let place = on(Os::Linux, folder).promise("a.txt").unwrap();
        assert_eq!(place.file, folder.join("a (1).txt"));
    }

    #[cfg(unix)]
    #[test]
    fn a_place_nobody_can_look_at_is_not_a_free_one() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("a file");
        write(&file, "").unwrap();
        let error = is_on_the_disk(&file.join("a.txt")).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::NotADirectory);
        assert!(!is_on_the_disk(&home.path().join("a.txt")).unwrap());
    }
}
