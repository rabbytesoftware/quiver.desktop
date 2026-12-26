use std::sync::mpsc;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use quiver_arrow_host::WindowToHost;
use quiver_platform::downloads::DownloadPlaces;
use quiver_platform::PageSpeaker;
use tempfile::TempDir;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

use super::*;
use crate::services::arrow_windows::embedded::page::downloads::CutOff;
use crate::services::arrow_windows::embedded::parent::ParentHandle;
use crate::services::arrow_windows::embedded::thread::FakeThread;
use crate::services::arrow_windows::embedded::Places;

const PAGE: &str = "arrow-app://0123abcd.localhost/";
const FILE: &str = "blob:arrow-app://0123abcd.localhost/7f";

type Answers = Rc<RefCell<Vec<Option<PathBuf>>>>;

struct Setup {
    folder: TempDir,
    places: Places,
    desk: DownloadDesk,
    files: FilesThread,
    answers: Answers,
    events: UnboundedReceiver<WindowToHost>,
    jobs: UnboundedReceiver<String>,
}

impl Setup {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let places = DownloadPlaces::inside(folder.path().to_owned());
        let places = Arc::new(Mutex::new(Some(places)));
        let files = FilesThread::start().unwrap();
        let (thread, jobs) = FakeThread::new();
        let (sent, events) = unbounded_channel();
        let work = PageWork {
            id: 7,
            url: PAGE.to_owned(),
            parent: ParentHandle::nowhere(),
            speaker: PageSpeaker::default(),
            places: places.clone(),
            files: files.clone(),
            events: sent,
            asks: unbounded_channel().0,
            thread: Arc::new(thread),
        };
        Self {
            folder,
            places,
            desk: DownloadDesk::of(&work),
            files,
            answers: Answers::default(),
            events,
            jobs,
        }
    }

    fn begin(
        &self,
        name: &str,
    ) {
        let suggested = SuggestedName::AsThePageGaveIt(name.to_owned());
        let answers = self.answers.clone();
        let answer = move |written| answers.borrow_mut().push(written);
        self.desk
            .begin(FILE.to_owned(), suggested, Instant::now(), answer);
    }

    fn part(
        &self,
        name: &str,
    ) -> PathBuf {
        let ending = if cfg!(windows) { "" } else { ".part" };
        self.folder.path().join(format!("{name}{ending}"))
    }
}

#[tokio::test]
async fn a_folder_that_answers_nothing_holds_up_no_thread_but_the_one_for_files() {
    let mut setup = Setup::new();
    let places = setup.places.clone();
    let stalled = places.lock().unwrap_or_else(PoisonError::into_inner);
    setup.begin("a.txt");
    assert_eq!(setup.answers.take(), []);
    drop(stalled);

    assert_eq!(setup.jobs.recv().await.as_deref(), Some("save 1 of 7"));
    let written = setup.part("a.txt");
    setup.desk.answer(1, Some(written.clone()));
    setup.desk.answer(1, Some(written.clone()));
    assert_eq!(setup.answers.take(), [Some(written.clone())]);

    std::fs::write(&written, "text").unwrap();
    setup.desk.has_ended(EndedDownload {
        written,
        is_whole: true,
    });
    setup.files.clone().has_done_what_was_posted().await;
    let kept = std::fs::read_to_string(setup.folder.path().join("a.txt"));
    assert_eq!(kept.unwrap(), "text");
}

#[tokio::test]
async fn what_waits_for_its_place_when_the_page_goes_is_refused_and_leaves_nothing() {
    let mut setup = Setup::new();
    let (go_on, waiting) = mpsc::channel::<()>();
    setup.files.post(move || waiting.recv().unwrap()).unwrap();
    setup.begin("a.txt");
    drop(CutOff(setup.desk.clone()));
    assert_eq!(setup.answers.take(), [None]);
    assert!(setup.events.try_recv().is_err());

    go_on.send(()).unwrap();
    setup.files.clone().has_done_what_was_posted().await;
    setup.desk.answer(1, Some(setup.part("a.txt")));
    assert_eq!(setup.answers.take(), []);
    assert_eq!(setup.events.try_recv(), Ok(WindowToHost::Gone));
    assert_eq!(setup.folder.path().read_dir().unwrap().count(), 0);
}

#[tokio::test]
async fn a_download_the_person_gave_up_is_forgotten_and_its_name_is_free() {
    let setup = Setup::new();
    setup.begin("a.txt");
    let written = setup.part("a.txt");
    setup.desk.was_given_up(written.clone());
    setup.files.clone().has_done_what_was_posted().await;
    let mut places = setup.places.lock().unwrap();
    let again = places.as_mut().unwrap().promise("a.txt").unwrap();
    assert_eq!(again.written, written);
}

#[tokio::test]
async fn what_has_ended_before_the_page_closes_counts_and_what_the_closing_ends_does_not() {
    let mut setup = Setup::new();
    let now = Instant::now();
    for (after, name) in (0..).zip(["whole.txt", "failed.txt", "cut.txt"]) {
        let suggested = SuggestedName::AsThePageGaveIt(name.to_owned());
        let from = format!("{FILE}{after}");
        let begun = now + after * Duration::from_secs(1);
        setup.desk.begin(from, suggested, begun, |_| {});
    }
    setup.files.clone().has_done_what_was_posted().await;
    let (go_on, waiting) = mpsc::channel::<()>();
    setup.files.post(move || waiting.recv().unwrap()).unwrap();
    for (name, is_whole) in [("whole.txt", true), ("failed.txt", false)] {
        let written = setup.part(name);
        std::fs::write(&written, "text").unwrap();
        setup.desk.has_ended(EndedDownload { written, is_whole });
    }
    let written = setup.part("cut.txt");
    std::fs::write(&written, "te").unwrap();
    setup.desk.close();
    setup.desk.has_ended(EndedDownload {
        written,
        is_whole: false,
    });
    drop(CutOff(setup.desk.clone()));
    go_on.send(()).unwrap();
    setup.files.clone().has_done_what_was_posted().await;

    let name = "failed.txt".to_owned();
    let told = [(); 2].map(|()| setup.events.try_recv().unwrap());
    assert_eq!(told, [WindowToHost::NotSaved { name }, WindowToHost::Gone]);
    let whole = std::fs::read_to_string(setup.folder.path().join("whole.txt"));
    assert_eq!(whole.unwrap(), "text");
    #[cfg(not(windows))]
    assert_eq!(setup.folder.path().read_dir().unwrap().count(), 1);
}
