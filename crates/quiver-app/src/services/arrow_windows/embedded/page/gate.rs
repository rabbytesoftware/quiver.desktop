use std::time::Instant;

use quiver_arrow_host::{ProtocolRequest, WindowToHost};
use quiver_platform::links::{LinkRule, LinkTarget};
#[cfg(not(target_os = "linux"))]
use quiver_platform::PageSpeaker;
use wry::http::Request;

use super::choice::Choice;
use super::pace::Pace;
use super::reply::PageReply;
use super::waiting::Waiting;
use super::PageWork;
use crate::services::arrow_windows::embedded::asks::PageAsk;
use crate::services::arrow_windows::embedded::page_job::PageJob;

#[derive(Clone)]
pub(in super::super) struct PageGate {
    rule: LinkRule,
    work: PageWork,
    waiting: Waiting,
    links: Pace,
}

impl PageGate {
    pub(super) fn of(
        work: PageWork,
        waiting: Waiting,
    ) -> Self {
        Self {
            rule: LinkRule::of_page(&work.url),
            work,
            waiting,
            links: Pace::default(),
        }
    }

    pub(super) fn serves(
        &self,
        request: Request<Vec<u8>>,
        reply: PageReply,
    ) {
        let id = self.waiting.keep(reply);
        let asked = WindowToHost::ProtocolRequest(request_of(id, request));
        if self.work.events.send(asked).is_err() {
            drop(self.waiting.take(id));
        }
    }

    pub fn hears(
        &self,
        from: &str,
        json: String,
    ) {
        if self.rule.decide(from) != LinkTarget::Page {
            return;
        }
        self.work.events.send(WindowToHost::Shim { json }).ok();
    }

    #[must_use]
    pub fn choice(
        &self,
        link: &str,
    ) -> Choice {
        if self.is_a_file_of_the_page(link) {
            return Choice::Download;
        }
        match self.rule.decide(link) {
            LinkTarget::Page | LinkTarget::Frame => Choice::Stay,
            LinkTarget::SystemBrowser => Choice::Browser,
            LinkTarget::Refuse => Choice::Ignore,
        }
    }

    pub fn acts_on(
        &self,
        choice: Choice,
        link: String,
        now: Instant,
    ) {
        match choice {
            Choice::Stay | Choice::Download => {}
            Choice::Browser => self.leaves_for(link, now),
            Choice::Ignore => {
                log::warn!("an arrow's page asked for an address Quiver does not open");
            }
        }
    }

    pub fn opens(
        &self,
        link: String,
        now: Instant,
    ) {
        match self.rule.decide(&link) {
            LinkTarget::Page => self.work.thread.post(PageJob::Load(self.work.id, link)),
            LinkTarget::SystemBrowser => self.leaves_for(link, now),
            LinkTarget::Frame | LinkTarget::Refuse => {
                log::warn!("an arrow's page asked for a window Quiver does not open");
            }
        }
    }

    fn leaves_for(
        &self,
        link: String,
        now: Instant,
    ) {
        if self.links.allows(now) {
            self.asks(PageAsk::OpenLink(link));
        }
    }

    #[must_use]
    pub fn is_a_file_of_the_page(
        &self,
        link: &str,
    ) -> bool {
        self.rule.is_own_file(link)
    }

    #[cfg(not(target_os = "linux"))]
    pub fn speaker(&self) -> PageSpeaker {
        self.work.speaker.clone()
    }

    #[cfg(windows)]
    pub fn tells_the_answer(&self) -> impl FnOnce(Option<String>) + Send + 'static {
        let (id, thread) = (self.work.id, self.work.thread.clone());
        move |given| thread.post(PageJob::AnswerDialog(id, given))
    }

    pub fn has_drawn(&self) {
        self.work.thread.post(PageJob::Draw(self.work.id));
    }

    pub fn has_closed(&self) {
        self.work.events.send(WindowToHost::Closed).ok();
    }

    #[cfg(any(test, not(target_os = "macos")))]
    pub fn presses(
        &self,
        chord: &'static str,
    ) {
        self.asks(PageAsk::Press(self.work.parent.window(), chord));
    }

    fn asks(
        &self,
        ask: PageAsk,
    ) {
        self.work.asks.send(ask).ok();
    }
}

fn request_of(
    id: u64,
    request: Request<Vec<u8>>,
) -> ProtocolRequest {
    let headers = request
        .headers()
        .iter()
        .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_owned())))
        .collect();
    ProtocolRequest {
        id,
        method: request.method().to_string(),
        uri: request.uri().to_string(),
        headers,
        body: request.into_body(),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use quiver_arrow_host::Headers;
    use quiver_platform::PageSpeaker;
    use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

    use super::*;
    use crate::services::arrow_windows::embedded::files_thread::FilesThread;
    use crate::services::arrow_windows::embedded::parent::ParentHandle;
    use crate::services::arrow_windows::embedded::thread::FakeThread;

    const PAGE: &str = "arrow-app://0123abcd.localhost/";
    const ID: u64 = 7;
    const LONGER_THAN_HTTP_READS: usize = 65_535;

    struct Setup {
        gate: PageGate,
        events: UnboundedReceiver<WindowToHost>,
        asked: UnboundedReceiver<PageAsk>,
        jobs: UnboundedReceiver<String>,
    }

    impl Setup {
        fn new() -> Self {
            let (sent, events) = unbounded_channel();
            let (asks, asked) = unbounded_channel();
            let (thread, jobs) = FakeThread::new();
            let work = PageWork {
                id: ID,
                url: PAGE.to_owned(),
                parent: ParentHandle::nowhere(),
                speaker: PageSpeaker::default(),
                places: Default::default(),
                files: FilesThread::start().unwrap(),
                events: sent,
                asks,
                thread: Arc::new(thread),
            };
            Self {
                gate: PageGate::of(work, Waiting::default()),
                events,
                asked,
                jobs,
            }
        }

        fn asked(&mut self) -> Vec<PageAsk> {
            std::iter::from_fn(|| self.asked.try_recv().ok()).collect()
        }

        fn events(&mut self) -> Vec<WindowToHost> {
            std::iter::from_fn(|| self.events.try_recv().ok()).collect()
        }
    }

    #[test]
    fn a_message_of_another_document_is_dropped() {
        let mut setup = Setup::new();
        let json = "{\"a\":1}".to_owned();
        for from in [
            "https://example.com/",
            "about:blank",
            "blob:arrow-app://0123abcd.localhost/7f",
            "",
        ] {
            setup.gate.hears(from, json.clone());
        }
        assert_eq!(setup.events(), []);

        let heard = [
            WindowToHost::Shim { json: json.clone() },
            WindowToHost::Shim { json: json.clone() },
        ];
        setup.gate.hears(PAGE, json.clone());
        let long = format!("{PAGE}#{}", "a".repeat(LONGER_THAN_HTTP_READS));
        setup.gate.hears(&long, json);
        assert_eq!(setup.events(), heard);
    }

    #[test]
    fn a_page_goes_only_where_the_rule_lets_it() {
        let site = "https://example.com/";
        for (link, wanted, asks) in [
            (format!("{PAGE}next"), Choice::Stay, vec![]),
            ("about:blank".to_owned(), Choice::Stay, vec![]),
            (
                site.to_owned(),
                Choice::Browser,
                vec![PageAsk::OpenLink(site.to_owned())],
            ),
            (format!("blob:{PAGE}7f"), Choice::Download, vec![]),
            ("blob:null/7f".to_owned(), Choice::Ignore, vec![]),
            ("data:text/html,a".to_owned(), Choice::Ignore, vec![]),
            ("file:///etc/passwd".to_owned(), Choice::Ignore, vec![]),
        ] {
            let mut setup = Setup::new();
            assert_eq!(setup.gate.choice(&link), wanted, "{link}");
            assert!(setup.asked().is_empty(), "{link}");
            setup.gate.acts_on(wanted, link.clone(), Instant::now());
            assert!(setup.asked() == asks, "{link}");
        }
    }

    #[test]
    fn a_new_window_of_the_arrow_opens_in_the_page_and_any_other_nowhere_or_in_the_browser() {
        let mut setup = Setup::new();
        let site = "https://example.com/";
        let now = Instant::now();
        setup.gate.opens(format!("{PAGE}next"), now);
        setup.gate.opens("about:blank".to_owned(), now);
        setup.gate.opens(site.to_owned(), now);
        assert_eq!(
            setup.jobs.try_recv().unwrap(),
            format!("load {ID} {PAGE}next")
        );
        assert!(setup.jobs.try_recv().is_err());
        assert!(setup.asked() == [PageAsk::OpenLink(site.to_owned())]);
    }

    #[test]
    fn of_two_links_at_once_only_the_first_leaves_and_another_page_has_its_own_turn() {
        let (mut one, mut other) = (Setup::new(), Setup::new());
        let now = Instant::now();
        let link = |name: &str| format!("https://example.com/{name}");
        one.gate.acts_on(Choice::Browser, link("first"), now);
        one.gate.opens(link("second"), now);
        other.gate.acts_on(Choice::Browser, link("third"), now);
        assert!(one.asked() == [PageAsk::OpenLink(link("first"))]);
        assert!(other.asked() == [PageAsk::OpenLink(link("third"))]);
    }

    #[test]
    fn a_request_reaches_the_host_as_the_page_made_it() {
        let mut setup = Setup::new();
        let request = Request::builder()
            .method("POST")
            .uri(format!("{PAGE}form?a=1"))
            .header("accept", "text/html")
            .body(b"hello".to_vec())
            .unwrap();
        setup.gate.serves(request, PageReply::nowhere());
        let wanted = ProtocolRequest {
            id: 0,
            method: "POST".to_owned(),
            uri: format!("{PAGE}form?a=1"),
            headers: [("accept", "text/html")].into_iter().collect::<Headers>(),
            body: b"hello".to_vec(),
        };
        assert_eq!(setup.events(), [WindowToHost::ProtocolRequest(wanted)]);
    }

    #[test]
    fn a_shortcut_is_pressed_in_the_window_of_the_page() {
        let mut setup = Setup::new();
        setup.gate.presses("ctrl-w");
        let window = ParentHandle::nowhere().window();
        assert!(setup.asked() == [PageAsk::Press(window, "ctrl-w")]);
    }

    #[cfg(windows)]
    #[test]
    fn the_answer_to_a_dialog_goes_back_to_the_page_that_asked() {
        let mut setup = Setup::new();
        let tell = setup.gate.tells_the_answer();
        std::thread::spawn(move || tell(Some("save-2".to_owned())))
            .join()
            .unwrap();
        let told = setup.jobs.try_recv().unwrap();
        assert_eq!(told, format!("answer {ID} Some(\"save-2\")"));
    }

    #[test]
    fn a_page_that_closes_itself_says_so() {
        let mut setup = Setup::new();
        setup.gate.has_closed();
        assert_eq!(setup.events(), [WindowToHost::Closed]);
    }
}
