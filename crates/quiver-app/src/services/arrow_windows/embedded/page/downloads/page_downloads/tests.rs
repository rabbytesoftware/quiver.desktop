use std::time::Duration;

use quiver_platform::PageSpeaker;
use tempfile::TempDir;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

use super::*;
use crate::services::arrow_windows::embedded::files_thread::FilesThread;
use crate::services::arrow_windows::embedded::parent::ParentHandle;
use crate::services::arrow_windows::embedded::thread::FakeThread;

const PAGE: &str = "arrow-app://0123abcd.localhost/";
const FILE: &str = "blob:arrow-app://0123abcd.localhost/7f";
const OTHER_FILE: &str = "blob:arrow-app://0123abcd.localhost/8a";
const SECOND: Duration = Duration::from_secs(1);

struct Setup {
    folder: TempDir,
    places: Places,
    downloads: PageDownloads,
    events: UnboundedReceiver<WindowToHost>,
}

impl Setup {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let places = DownloadPlaces::inside(folder.path().to_owned());
        Self::with(folder, Arc::new(Mutex::new(Some(places))))
    }

    fn with(
        folder: TempDir,
        places: Places,
    ) -> Self {
        let (sent, events) = unbounded_channel();
        let work = PageWork {
            id: 7,
            url: PAGE.to_owned(),
            parent: ParentHandle::nowhere(),
            speaker: PageSpeaker::default(),
            places: places.clone(),
            files: FilesThread::start().unwrap(),
            events: sent,
            asks: unbounded_channel().0,
            thread: Arc::new(FakeThread::new().0),
        };
        Self {
            folder,
            places,
            downloads: PageDownloads::of(&work),
            events,
        }
    }

    fn begin(
        &self,
        name: &str,
        now: Instant,
    ) -> Option<PathBuf> {
        let suggested = self.folder.path().join(name);
        self.downloads.begin(FILE.to_owned(), &free(suggested), now)
    }

    fn ends(
        &self,
        written: &Path,
        is_whole: bool,
    ) {
        self.downloads.has_ended(&EndedDownload {
            from: FILE.to_owned(),
            written: Some(written.to_owned()),
            is_whole,
        });
    }

    fn ends_without_a_name(
        &self,
        is_whole: bool,
    ) {
        self.downloads.has_ended(&EndedDownload {
            from: FILE.to_owned(),
            written: None,
            is_whole,
        });
    }

    fn files(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.folder.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort_unstable();
        names
    }

    fn told(&mut self) -> Vec<WindowToHost> {
        std::iter::from_fn(|| self.events.try_recv().ok()).collect()
    }
}

fn free(file: PathBuf) -> SuggestedName {
    SuggestedName::FreeInItsFolder(file)
}

fn given(name: &str) -> SuggestedName {
    SuggestedName::AsThePageGaveIt(name.to_owned())
}

fn not_saved(name: &str) -> WindowToHost {
    WindowToHost::NotSaved {
        name: Some(name.to_owned()),
    }
}

#[test]
fn a_page_saves_its_own_file_under_a_free_name_in_downloads() {
    let mut setup = Setup::new();
    let now = Instant::now();
    for (number, wanted) in [(0, "a ñ.txt"), (1, "a ñ (1).txt"), (2, "a ñ (2).txt")] {
        let suggested = SuggestedName::FreeInItsFolder("/somewhere/else/a ñ.txt".into());
        let written = setup
            .downloads
            .begin(FILE.to_owned(), &suggested, now + number * SECOND);
        let written = written.unwrap();
        std::fs::write(&written, "text").unwrap();
        setup.ends(&written, true);
        assert!(setup.files().contains(&wanted.to_owned()), "{wanted}");
    }
    assert_eq!(setup.files().len(), 3);
    assert_eq!(setup.told(), []);
}

#[test]
fn what_is_not_the_page_s_own_is_not_begun() {
    let mut setup = Setup::new();
    let web = "https://example.com/c".to_owned();
    let begun = setup.downloads.begin(web, &given("c"), Instant::now());
    assert_eq!(begun, None);
    assert_eq!(setup.told(), []);
}

#[test]
fn of_two_files_at_once_the_second_is_told_and_the_same_one_again_is_not() {
    let mut setup = Setup::new();
    let now = Instant::now();
    assert!(setup.begin("a.txt", now).is_some());
    assert_eq!(setup.begin("a.txt", now), None);
    assert_eq!(setup.told(), []);
    let another = setup
        .downloads
        .begin(OTHER_FILE.to_owned(), &given("b.txt"), now);
    assert_eq!(another, None);
    assert_eq!(setup.told(), [not_saved("b.txt")]);
}

#[test]
fn a_double_click_that_makes_a_new_address_is_the_same_file() {
    for (first, again) in [
        ("export.json", "export.json"),
        ("export.json", "export (1).json"),
        ("report.v2.pdf", "report (1).v2.pdf"),
        ("report.v2.pdf", "report.v2 (1).pdf"),
        ("a.b.tar.gz", "a.b (1).tar.gz"),
        ("notes", "notes (1)"),
    ] {
        let mut setup = Setup::new();
        let now = Instant::now();
        assert!(setup.begin(first, now).is_some());
        let suggested = setup.folder.path().join(again);
        let begun = setup
            .downloads
            .begin(OTHER_FILE.to_owned(), &free(suggested), now);
        assert_eq!(begun, None);
        assert_eq!(setup.told(), [], "{again}");
    }
}

#[test]
fn the_same_file_refused_while_it_is_saved_does_not_end_the_first() {
    for reports in [0, 1] {
        let mut setup = Setup::new();
        let now = Instant::now();
        let written = setup.begin("a.txt", now).unwrap();
        std::fs::write(&written, "text").unwrap();
        assert_eq!(setup.begin("a.txt", now), None);
        for _ in 0..reports {
            setup.ends_without_a_name(false);
        }
        setup.ends_without_a_name(true);
        assert_eq!(setup.files(), ["a.txt"]);
        assert_eq!(setup.told(), []);
    }
}

#[test]
fn a_number_wry_gave_is_taken_off_before_quiver_gives_its_own() {
    let folder = tempfile::tempdir().unwrap();
    for taken in ["report.v2.pdf", "report (1).v2.pdf", ".env", "a.txt"] {
        std::fs::write(folder.path().join(taken), "").unwrap();
    }
    for (suggested, wanted) in [
        ("report (2).v2.pdf", "report.v2.pdf"),
        ("report (3).v2.pdf", "report (3).v2.pdf"),
        ("report.v2 (1).pdf", "report.v2.pdf"),
        (" (1).env", ".env"),
        ("a (1).txt", "a.txt"),
        ("a (01).txt", "a (01).txt"),
        ("a (x).txt", "a (x).txt"),
        ("b (1).txt", "b (1).txt"),
        ("b.txt", "b.txt"),
    ] {
        let suggested = folder.path().join(suggested);
        assert_eq!(
            without_the_number(&suggested, |name| {
                suggested.with_file_name(name).exists()
            }),
            wanted
        );
    }
    let nameless = folder.path().join("inside").with_file_name(" (1)");
    assert_eq!(without_the_number(&nameless, |_| true), "");
}

#[test]
fn a_file_keeps_its_name_and_ending_when_wry_numbered_it() {
    let setup = Setup::new();
    std::fs::write(setup.folder.path().join("report.v2.pdf"), "").unwrap();
    let written = setup.begin("report (1).v2.pdf", Instant::now()).unwrap();
    std::fs::write(&written, "text").unwrap();
    setup.ends(&written, true);
    assert_eq!(setup.files(), ["report.v2 (1).pdf", "report.v2.pdf"]);
}

#[test]
fn a_download_that_fails_is_told_and_leaves_nothing_but_its_free_name() {
    let mut setup = Setup::new();
    let now = Instant::now();
    let written = setup.begin("a.txt", now).unwrap();
    #[cfg(not(windows))]
    std::fs::write(&written, "half").unwrap();
    setup.ends(&written, false);
    setup.ends(&written, true);
    assert_eq!(setup.files(), Vec::<String>::new());
    assert_eq!(setup.told(), [not_saved("a.txt")]);
    assert_eq!(setup.begin("a.txt", now + SECOND), Some(written));
}

#[test]
fn a_file_that_is_not_there_is_not_announced_as_finished() {
    let mut setup = Setup::new();
    let written = setup.begin("a.txt", Instant::now()).unwrap();
    setup.ends(&written, true);
    assert_eq!(setup.told(), [not_saved("a.txt")]);
}

#[test]
fn what_is_cut_off_or_given_up_leaves_nothing_and_is_not_told() {
    let mut setup = Setup::new();
    let now = Instant::now();
    let given_up = setup.begin("a.txt", now).unwrap();
    let cut_off = setup.begin("b.txt", now + SECOND).unwrap();
    #[cfg(not(windows))]
    for written in [&given_up, &cut_off] {
        std::fs::write(written, "half").unwrap();
    }
    setup.downloads.was_given_up(&given_up);
    setup.downloads.close();
    setup.ends(&cut_off, false);
    setup.downloads.cut_off();
    setup.ends(&cut_off, true);
    assert_eq!(setup.begin("c.txt", now + 2 * SECOND), None);
    assert_eq!(setup.files(), Vec::<String>::new());
    assert_eq!(setup.told(), []);
}

#[test]
fn a_failure_that_was_held_is_told_when_the_page_closes() {
    let mut setup = Setup::new();
    let now = Instant::now();
    let written = setup.begin("a.txt", now).unwrap();
    if cfg!(not(windows)) {
        std::fs::write(written, "half").unwrap();
    }
    assert_eq!(setup.begin("a.txt", now), None);
    setup.ends_without_a_name(false);
    assert_eq!(setup.told(), []);
    setup.downloads.close();
    setup.downloads.cut_off();
    assert_eq!(setup.told(), [not_saved("a.txt")]);
    assert_eq!(setup.files(), Vec::<String>::new());
    assert_eq!(setup.begin("a.txt", now + SECOND), None);
}

#[test]
fn a_failure_of_one_of_two_with_one_address_is_told_without_a_name() {
    let mut setup = Setup::new();
    let now = Instant::now();
    assert!(setup.begin("a.txt", now).is_some());
    assert_eq!(setup.begin("a.txt", now), None);
    setup.ends_without_a_name(false);
    let again = setup.begin("a.txt", now + SECOND).unwrap();
    setup.ends_without_a_name(false);
    assert_eq!(setup.told(), [WindowToHost::NotSaved { name: None }]);
    std::fs::write(again, "text").unwrap();
    setup.ends_without_a_name(true);
    setup.downloads.close();
    setup.downloads.cut_off();
    assert_eq!(setup.files(), ["a (1).txt"]);
    assert_eq!(setup.told(), []);
}

#[test]
fn two_pages_never_get_the_same_place() {
    let one = Setup::new();
    let other = Setup::with(tempfile::tempdir().unwrap(), one.places.clone());
    let now = Instant::now();
    let [first, second] = [&one, &other].map(|page| page.begin("a.txt", now));
    assert!(first.is_some());
    assert_ne!(first, second);
}

#[test]
fn a_folder_that_is_not_there_or_cannot_be_is_told() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("a file");
    std::fs::write(&file, "").unwrap();
    let inside_a_file = DownloadPlaces::inside(file.join("Downloads"));
    for places in [None, Some(inside_a_file)] {
        let places = Arc::new(Mutex::new(places));
        let mut setup = Setup::with(tempfile::tempdir().unwrap(), places);
        assert_eq!(setup.begin("a\u{202e}.txt", Instant::now()), None);
        assert_eq!(setup.told(), [not_saved("a_.txt")]);
    }
}

#[test]
fn a_number_the_page_gave_itself_stays() {
    let setup = Setup::new();
    let now = Instant::now();
    let names = ["a.txt", "a (1).txt"].map(given);
    for (after, name) in (0..).zip(&names) {
        let begun = setup
            .downloads
            .begin(FILE.to_owned(), name, now + after * SECOND);
        std::fs::write(begun.unwrap(), "text").unwrap();
    }
    setup.downloads.close();
    assert_eq!(setup.files().len(), 2);
    let files = setup.files().concat();
    assert!(files.starts_with("a (1).txt"), "{files}");
}
