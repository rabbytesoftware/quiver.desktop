use std::sync::Mutex;

use async_trait::async_trait;
use quiver_arrow_host::{ArrowRequest, ArrowResponse, Headers, ProtocolRequest, WsRelay};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;

use super::*;
use crate::services::Error;
use quiver_arrow_host::{PageBounds, WindowToHost};

struct FakePage {
    args: PageArgs,
    from_host: UnboundedReceiver<HostToWindow>,
    to_host: UnboundedSender<WindowToHost>,
    killed: oneshot::Receiver<()>,
}

impl FakePage {
    fn told(&mut self) -> Vec<HostToWindow> {
        std::iter::from_fn(|| self.from_host.try_recv().ok()).collect()
    }
}

struct KillSignal(Option<oneshot::Sender<()>>);

impl Drop for KillSignal {
    fn drop(&mut self) {
        if let Some(tx) = self.0.take() {
            let _ = tx.send(());
        }
    }
}

#[derive(Default)]
struct FakeLauncher {
    launched: Mutex<Vec<FakePage>>,
    fail: Mutex<bool>,
}

impl FakeLauncher {
    fn take(
        &self,
        index: usize,
    ) -> FakePage {
        self.launched.lock().unwrap().remove(index)
    }

    fn count(&self) -> usize {
        self.launched.lock().unwrap().len()
    }
}

impl PageLauncher for FakeLauncher {
    fn launch(
        &self,
        args: &PageArgs,
    ) -> Result<PageChannels> {
        if *self.fail.lock().unwrap() {
            return Err(Error::Page("no helper binary".into()));
        }
        let (to_page, from_host) = unbounded_channel();
        let (to_host, from_page) = unbounded_channel();
        let (kill_tx, killed) = oneshot::channel();
        self.launched.lock().unwrap().push(FakePage {
            args: args.clone(),
            from_host,
            to_host,
            killed,
        });
        Ok(PageChannels {
            to_page,
            from_page,
            guard: Box::new(KillSignal(Some(kill_tx))),
        })
    }
}

struct EchoUpstream;

#[async_trait]
impl ArrowUpstream for EchoUpstream {
    async fn request(
        &self,
        req: ArrowRequest,
    ) -> quiver_arrow_host::Result<ArrowResponse> {
        Ok(ArrowResponse::new(200, req.uri.into_bytes()))
    }

    async fn open_ws(
        &self,
        _: &str,
    ) -> quiver_arrow_host::Result<Box<dyn WsRelay>> {
        Err(quiver_arrow_host::Error::Upstream("unused".into()))
    }
}

fn windows() -> (ArrowWindows, Arc<FakeLauncher>) {
    let launcher = Arc::new(FakeLauncher::default());
    let windows = ArrowWindows::new(
        launcher.clone(),
        Arc::new(ArrowHosts::new()),
        Arc::new(EchoUpstream),
    );
    (windows, launcher)
}

const CHAT: &str = "github.com/user/chat";
const BOARD: &str = "github.com/user/board";
const BOUNDS: PageBounds = PageBounds {
    x: 0.0,
    y: 46.0,
    width: 900.0,
    height: 534.0,
};

fn open(
    windows: &ArrowWindows,
    namespace: &str,
) -> Result<()> {
    windows.open_in("local", namespace, "Chat", ParentHandle::nowhere())
}

fn open_now(windows: &ArrowWindows) -> serde_json::Value {
    windows.snapshot()["open"].clone()
}

#[tokio::test]
async fn the_same_arrow_on_two_hosts_has_two_addresses() {
    let (windows, launcher) = windows();
    for connection in ["local", "remote-1"] {
        let opened = windows.open_in(connection, CHAT, "Chat", ParentHandle::nowhere());
        opened.unwrap();
    }
    assert_ne!(launcher.take(0).args.url, launcher.take(0).args.url);
}

#[tokio::test]
async fn a_page_opens_on_the_address_of_its_arrow_and_gets_the_keyboard() {
    let (windows, launcher) = windows();
    open(&windows, CHAT).unwrap();
    let mut helper = launcher.take(0);
    assert_eq!(helper.args.title, "Chat");
    assert!(helper.args.url.starts_with("arrow-app://"));
    assert!(helper.args.url.ends_with(".localhost/"));
    assert_eq!(helper.told(), [HostToWindow::Focus]);
    assert_eq!(open_now(&windows), serde_json::json!([CHAT]));
}

#[tokio::test]
async fn protocol_requests_are_answered_through_the_arrow_host_with_the_same_id() {
    let (windows, launcher) = windows();
    open(&windows, CHAT).unwrap();
    let mut helper = launcher.take(0);
    assert_eq!(helper.from_host.recv().await, Some(HostToWindow::Focus));

    let url = helper.args.url.clone();
    helper
        .to_host
        .send(WindowToHost::ProtocolRequest(ProtocolRequest {
            id: 41,
            method: "GET".into(),
            uri: format!("{url}page?x=1"),
            headers: Headers::new(),
            body: Vec::new(),
        }))
        .unwrap();

    let Some(HostToWindow::ProtocolResponse(answer)) = helper.from_host.recv().await else {
        panic!("expected a protocol response");
    };
    assert_eq!((answer.id, answer.status), (41, 200));
    assert_eq!(answer.body, b"/v0/ui/github.com%2Fuser%2Fchat/page?x=1");
    assert!(answer.headers.contains("content-security-policy"));
}

#[tokio::test]
async fn any_number_of_arrows_stays_open() {
    let (windows, launcher) = windows();
    let mut names: Vec<String> = (0..9).map(|n| format!("github.com/user/{n}")).collect();
    for name in names.iter().rev() {
        open(&windows, name).unwrap();
    }
    names.sort_unstable();
    assert_eq!(open_now(&windows), serde_json::json!(names));
    for helper in launcher.launched.lock().unwrap().iter_mut() {
        assert!(helper.killed.try_recv().is_err());
    }
}

#[tokio::test]
async fn only_the_page_that_is_named_is_told_to_reload_or_to_take_the_keyboard() {
    let (windows, launcher) = windows();
    open(&windows, CHAT).unwrap();
    open(&windows, BOARD).unwrap();
    let (mut chat, mut board) = (launcher.take(0), launcher.take(0));
    chat.told();
    board.told();
    windows.reload(CHAT);
    windows.focus(CHAT);
    assert_eq!(chat.told(), [HostToWindow::Reload, HostToWindow::Focus]);
    assert_eq!(board.told(), []);
}

#[tokio::test]
async fn a_page_lies_where_its_window_says_also_when_that_was_said_first() {
    let (windows, launcher) = windows();
    windows.set_bounds(CHAT, BOUNDS);
    open(&windows, CHAT).unwrap();
    let mut chat = launcher.take(0);
    assert_eq!(
        chat.told(),
        [HostToWindow::Bounds(BOUNDS), HostToWindow::Focus]
    );

    let wider = PageBounds {
        width: 1200.0,
        ..BOUNDS
    };
    windows.set_bounds(CHAT, wider);
    windows.set_bounds(CHAT, wider);
    assert_eq!(chat.told(), [HostToWindow::Bounds(wider)]);
}

#[tokio::test]
async fn stop_ends_the_page_and_forgets_where_it_lay() {
    let (windows, launcher) = windows();
    windows.set_bounds(CHAT, BOUNDS);
    open(&windows, CHAT).unwrap();
    let chat = launcher.take(0);

    windows.stop(CHAT);
    chat.killed.await.unwrap();
    assert_eq!(open_now(&windows), serde_json::json!([]));

    open(&windows, CHAT).unwrap();
    assert_eq!(launcher.take(0).told(), [HostToWindow::Focus]);
}

#[tokio::test]
async fn a_page_that_ends_is_forgotten_and_told_and_another_can_open() {
    for (ends, told) in [
        (
            Some(WindowToHost::Closed),
            WindowEvent::Closed {
                namespace: CHAT.into(),
            },
        ),
        (
            Some(WindowToHost::Failed),
            WindowEvent::Failed {
                namespace: CHAT.into(),
            },
        ),
        (
            None,
            WindowEvent::Closed {
                namespace: CHAT.into(),
            },
        ),
    ] {
        let (windows, launcher) = windows();
        let mut events = windows.subscribe();
        open(&windows, CHAT).unwrap();
        let mut chat = launcher.take(0);
        if let Some(ends) = ends {
            chat.to_host.send(ends).unwrap();
        }
        drop(chat.to_host);
        assert_eq!(events.recv().await, Some(told));
        assert_eq!(chat.killed.try_recv(), Ok(()));
        assert_eq!(open_now(&windows), serde_json::json!([]));
        open(&windows, CHAT).unwrap();
        assert_eq!(launcher.count(), 1);
    }
}

#[tokio::test]
async fn what_a_page_could_not_save_is_told_after_its_window_closed_too() {
    let not_saved = |name: &str| WindowToHost::NotSaved {
        name: Some(name.into()),
    };
    let (windows, launcher) = windows();
    let mut events = windows.subscribe();
    open(&windows, CHAT).unwrap();
    let chat = launcher.take(0);
    chat.to_host.send(not_saved("a.txt")).unwrap();
    windows.stop(CHAT);
    chat.killed.await.unwrap();
    chat.to_host.send(WindowToHost::Closed).unwrap();
    chat.to_host.send(not_saved("b.txt")).unwrap();
    for name in ["a.txt", "b.txt"] {
        let told = WindowEvent::NotSaved {
            namespace: CHAT.into(),
            name: Some(name.into()),
        };
        assert_eq!(events.recv().await, Some(told));
    }
    drop(chat.to_host);

    open(&windows, BOARD).unwrap();
    let board = launcher.take(0);
    for message in [WindowToHost::Closed, not_saved("c.txt")] {
        board.to_host.send(message).unwrap();
    }
    for told in [
        WindowEvent::Closed {
            namespace: BOARD.into(),
        },
        WindowEvent::NotSaved {
            namespace: BOARD.into(),
            name: Some("c.txt".into()),
        },
    ] {
        assert_eq!(events.recv().await, Some(told));
    }
}

#[tokio::test]
async fn what_a_page_asked_for_before_its_window_closed_is_not_answered_after_it() {
    let (windows, launcher) = windows();
    open(&windows, CHAT).unwrap();
    let mut chat = launcher.take(0);
    chat.to_host
        .send(WindowToHost::ProtocolRequest(ProtocolRequest {
            id: 1,
            method: "GET".into(),
            uri: chat.args.url.clone(),
            headers: Headers::default(),
            body: Vec::new(),
        }))
        .unwrap();
    windows.stop(CHAT);
    assert_eq!(chat.from_host.recv().await, Some(HostToWindow::Focus));
    assert_eq!(chat.from_host.recv().await, None);
}

#[tokio::test]
async fn nothing_is_left_of_windows_that_closed_though_somebody_keeps_their_senders() {
    let (windows, launcher) = windows();
    let mut kept = Vec::new();
    for _ in 0..9 {
        open(&windows, CHAT).unwrap();
        kept.push(launcher.take(0).to_host);
        windows.stop(CHAT);
    }
    for sender in &kept {
        sender.send(WindowToHost::Gone).unwrap();
    }
    for sender in &kept {
        sender.closed().await;
    }
    let runtime = tokio::runtime::Handle::current();
    assert_eq!(runtime.metrics().num_alive_tasks(), 0);
}

#[tokio::test]
async fn a_launch_that_fails_leaves_nothing_open() {
    let (windows, launcher) = windows();
    *launcher.fail.lock().unwrap() = true;
    assert!(open(&windows, CHAT).is_err());
    assert_eq!(open_now(&windows), serde_json::json!([]));
}

#[tokio::test]
async fn shutdown_ends_every_page_can_come_twice_and_nothing_opens_after_it() {
    let (windows, launcher) = windows();
    open(&windows, CHAT).unwrap();
    open(&windows, BOARD).unwrap();
    let (chat, board) = (launcher.take(0), launcher.take(0));

    windows.shutdown();
    windows.shutdown();
    chat.killed.await.unwrap();
    board.killed.await.unwrap();
    assert_eq!(open_now(&windows), serde_json::json!([]));

    open(&windows, CHAT).unwrap();
    assert_eq!(launcher.count(), 0);
}
