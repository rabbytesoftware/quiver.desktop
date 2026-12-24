use std::collections::HashSet;
use std::io;
use std::path::PathBuf;

use super::download_name::DownloadName;

const FOLDER: &str = "Downloads";

pub struct DownloadPlaces {
    folder: PathBuf,
    promised: HashSet<String>,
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
            promised: HashSet::new(),
        }
    }

    pub fn next(
        &mut self,
        suggested: &str,
    ) -> io::Result<PathBuf> {
        std::fs::create_dir_all(&self.folder)?;
        let wanted = DownloadName::of(suggested);
        let mut name = wanted.first();
        let mut number = 0;
        while !self.is_free(&name) {
            number += 1;
            name = wanted.numbered(number);
        }
        self.promised.insert(name.to_lowercase());
        Ok(self.folder.join(name))
    }

    fn is_free(
        &self,
        name: &str,
    ) -> bool {
        let is_on_the_disk = self.folder.join(name).symlink_metadata().is_ok();
        !is_on_the_disk && !self.promised.contains(&name.to_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_download_never_goes_over_a_file_or_another_download() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("Downloads");
        let mut places = DownloadPlaces::inside(folder.clone());
        assert_eq!(places.next("a.txt").unwrap(), folder.join("a.txt"));
        assert_eq!(places.next("A.txt").unwrap(), folder.join("A (1).txt"));

        std::fs::write(folder.join("b.txt"), "kept").unwrap();
        assert_eq!(places.next("b.txt").unwrap(), folder.join("b (1).txt"));
        assert_eq!(places.next("b.txt").unwrap(), folder.join("b (2).txt"));
    }

    #[test]
    fn a_download_stays_in_its_folder() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("Downloads");
        let mut places = DownloadPlaces::inside(folder.clone());
        for suggested in ["../a.txt", "/etc/passwd", "..", "C:\\a.txt", "a/../../b"] {
            let place = places.next(suggested).unwrap();
            assert_eq!(place.parent(), Some(folder.as_path()), "{suggested}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_nowhere_is_taken_too() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().to_owned();
        std::os::unix::fs::symlink(folder.join("gone"), folder.join("a.txt")).unwrap();
        let mut places = DownloadPlaces::inside(folder.clone());
        assert_eq!(places.next("a.txt").unwrap(), folder.join("a (1).txt"));
    }
}
