use tokio::sync::oneshot;

use super::*;
use crate::manager::testing::{HeldConnection, Scripted, Tick};

type Switched = Result<Option<JoinHandle<()>>>;

fn is_superseded(switched: &Switched) -> bool {
    matches!(switched, Err(Error::Superseded))
}

fn begin_switch(
    manager: &Arc<ConnectionManager>,
    held: &HeldConnection,
) -> JoinHandle<Switched> {
    let (manager, next) = (Arc::clone(manager), held.boxed());
    tokio::spawn(async move {
        let id = next.config().id.clone();
        manager.switch_to(&id, async { Ok(next) }).await
    })
}

async fn never_prepared() -> Result<Box<dyn QuiverConnection>> {
    panic!("nothing is prepared for the host in place")
}

struct Here {
    manager: Arc<ConnectionManager>,
    events: Arc<RecordingEvents>,
    hand: Hand,
    torn_down: Arc<AtomicBool>,
    core: Arc<Scripted>,
}

async fn ready_here(answers: &[bool]) -> Here {
    let torn_down = Arc::new(AtomicBool::new(false));
    let core = Arc::new(Scripted::answering(answers));
    let mut local = StubConnection::new("local", Arc::clone(&torn_down));
    local.transport = core.clone();
    let h = harness(Box::new(local), None);
    for id in ["a", "b", "c"] {
        knows(&h.manager, id);
    }
    h.manager.start().await;
    Here {
        manager: Arc::new(h.manager),
        events: h.events,
        hand: h.hand,
        torn_down,
        core,
    }
}

#[tokio::test]
async fn a_newer_wish_drops_a_start_and_ends_what_it_began() {
    let here = ready_here(&[]).await;
    let held = HeldConnection::new("a");
    let older = begin_switch(&here.manager, &held);
    held.began.notified().await;

    let next = StubConnection::boxed_of_kind("b", ConnectionKind::Remote);
    let newer = here.manager.switch_to("b", async { Ok(next) }).await;

    assert!(newer.is_ok());
    assert!(is_superseded(&older.await.unwrap()));
    assert!(held.is_torn_down());
    assert!(here.torn_down.load(Ordering::Relaxed));
    let wanted = ["Starting", "Ready", "Starting", "b", "Ready"];
    assert_eq!(here.events.told(), wanted);
}

#[tokio::test]
async fn going_back_to_the_host_in_place_leaves_it_untouched() {
    let here = ready_here(&[]).await;
    let held = HeldConnection::new("a");
    let older = begin_switch(&here.manager, &held);
    held.began.notified().await;

    let back = here.manager.switch_to("local", never_prepared()).await;

    assert!(matches!(back, Ok(None)));
    assert!(is_superseded(&older.await.unwrap()));
    assert!(held.is_torn_down());
    assert!(!here.torn_down.load(Ordering::Relaxed));
    assert_eq!(here.events.told(), ["Starting", "Ready"]);
}

#[tokio::test]
async fn until_the_install_the_old_connection_is_asked_and_says_how_it_is() {
    let here = ready_here(&[false, false, true]).await;
    let held = HeldConnection::new("a");
    let switching = begin_switch(&here.manager, &held);
    held.began.notified().await;

    here.hand.tick(&[Tick::Usual; 3]);
    let told = here.events.told_all(4).await;

    assert_eq!(told, ["Starting", "Ready", "Disconnected", "Ready"]);
    assert_eq!(here.core.left(), 0);
    assert_eq!(here.manager.active_connection().await.id, "local");
    assert!(!here.torn_down.load(Ordering::Relaxed));
    held.go_on.notify_one();
    switching.await.unwrap().unwrap();
    assert_eq!(here.events.told()[4..], ["Starting", "a", "Ready"]);
}

#[tokio::test]
async fn of_three_quick_wishes_only_the_last_is_installed() {
    let here = ready_here(&[]).await;
    let (a, b) = (HeldConnection::new("a"), HeldConnection::new("b"));
    let first = begin_switch(&here.manager, &a);
    a.began.notified().await;
    let second = begin_switch(&here.manager, &b);
    b.began.notified().await;
    let last = StubConnection::boxed_of_kind("c", ConnectionKind::Remote);
    let third = here.manager.switch_to("c", async { Ok(last) }).await;
    assert!(is_superseded(&first.await.unwrap()));
    assert!(is_superseded(&second.await.unwrap()));
    assert!(third.is_ok());
    assert!(a.is_torn_down() && b.is_torn_down());
    let installed: Vec<String> = {
        let changes = here.events.changes.lock().unwrap();
        changes
            .iter()
            .map(|state| state.active_id.clone())
            .collect()
    };
    assert_eq!(installed, ["c"]);
}

#[tokio::test]
async fn the_same_wish_twice_is_one_switch() {
    let here = ready_here(&[]).await;
    let held = HeldConnection::new("a");
    let first = begin_switch(&here.manager, &held);
    held.began.notified().await;

    let again = here.manager.switch_to("a", never_prepared());
    let (again, ()) = tokio::join!(again, async { held.go_on.notify_one() });

    assert!(first.await.unwrap().is_ok());
    assert!(is_superseded(&again), "the first one answers for both");
    assert!(!held.is_torn_down());
    assert_eq!(here.manager.active_connection().await.id, "a");
}

#[tokio::test]
async fn a_remote_that_is_removed_ends_the_switch_to_it_at_once() {
    let here = ready_here(&[]).await;
    let held = HeldConnection::new("a");
    let switching = begin_switch(&here.manager, &held);
    held.began.notified().await;

    here.manager.remove_connection("a").await.unwrap();

    let switched = switching.await.unwrap();
    assert!(matches!(switched, Err(Error::ConnectionNotFound(id)) if id == "a"));
    assert!(held.is_torn_down());
    assert_eq!(here.events.told(), ["Starting", "Ready", "local"]);
}

#[tokio::test]
async fn a_remote_renamed_during_the_switch_to_it_arrives_with_its_new_name() {
    let here = ready_here(&[]).await;
    let held = HeldConnection::new("a");
    let switching = begin_switch(&here.manager, &held);
    held.began.notified().await;

    let renamed = here.manager.rename_connection("a", "Lab".into()).await;
    renamed.unwrap();
    assert_eq!(here.manager.active_connection().await.id, "local");
    held.go_on.notify_one();
    switching.await.unwrap().unwrap();

    let listed = here.manager.get_connections().await;
    assert_eq!(listed.active_id, "a");
    assert_eq!(listed.connections[1].name, "Lab");
}

#[tokio::test]
async fn closing_quiver_during_a_switch_ends_both_connections() {
    let here = ready_here(&[]).await;
    let held = HeldConnection::new("a");
    let switching = begin_switch(&here.manager, &held);
    held.began.notified().await;

    here.manager.shutdown().await;

    assert!(held.is_torn_down());
    assert!(here.torn_down.load(Ordering::Relaxed));
    assert!(is_superseded(&switching.await.unwrap()));
    let late = here.manager.switch_to("b", never_prepared()).await;
    assert!(is_superseded(&late));
    assert_eq!(here.events.told(), ["Starting", "Ready"]);
}

#[tokio::test]
async fn closing_quiver_during_its_first_start_ends_what_it_began() {
    let held = HeldConnection::new("local");
    let manager = Arc::new(manager_with(held.boxed()));
    let starting = tokio::spawn({
        let manager = Arc::clone(&manager);
        async move { manager.start().await }
    });
    held.began.notified().await;
    manager.shutdown().await;
    assert!(held.is_torn_down());
    starting.await.unwrap();
}

#[tokio::test]
async fn a_first_start_that_never_answers_holds_neither_a_switch_nor_a_question() {
    let held = HeldConnection::new("local");
    let h = harness(held.boxed(), None);
    knows(&h.manager, "a");
    let manager = Arc::new(h.manager);
    let starting = tokio::spawn({
        let manager = Arc::clone(&manager);
        async move { manager.start().await }
    });
    held.began.notified().await;

    manager.transport().await;
    assert_eq!(manager.get_connections().await.active_id, "local");
    manager.rename_connection("a", "Lab".into()).await.unwrap();
    let next = StubConnection::boxed_of_kind("a", ConnectionKind::Remote);
    manager.switch_to("a", async { Ok(next) }).await.unwrap();

    starting.await.unwrap();
    assert!(held.is_torn_down());
    let wanted = [
        "Starting",
        "local",
        "Disconnected",
        "Starting",
        "a",
        "Ready",
    ];
    assert_eq!(h.events.told(), wanted);
    manager.start().await;
    assert_eq!(manager.active_connection().await.id, "a");
}

#[tokio::test]
async fn a_lost_remote_that_is_gone_at_the_end_of_its_retry_is_still_lost() {
    let lost = StubConnection {
        starts: CoreStatus::Disconnected,
        ..StubConnection::of_kind("a", ConnectionKind::Remote, Arc::default())
    };
    let h = harness(Box::new(lost), None);
    knows(&h.manager, "a");
    h.manager.start().await;
    let manager = Arc::new(h.manager);
    let held = HeldConnection::new("a");
    let switching = begin_switch(&manager, &held);
    held.began.notified().await;
    let forget = |remotes: &mut Vec<ConnectionConfig>| {
        remotes.clear();
        Ok(())
    };
    manager.remotes.change(forget).unwrap();
    held.go_on.notify_one();

    let switched = switching.await.unwrap();
    assert!(matches!(switched, Err(Error::ConnectionNotFound(id)) if id == "a"));
    let once = ["Starting", "Disconnected"];
    assert_eq!(h.events.told(), [once, once].concat());
}

#[tokio::test]
async fn a_lost_local_core_is_started_again_in_its_place() {
    let torn_down = Arc::new(AtomicBool::new(false));
    let lost = StubConnection {
        starts: CoreStatus::Disconnected,
        ..StubConnection::new("local", Arc::clone(&torn_down))
    };
    let h = harness(Box::new(lost), None);
    h.manager.start().await;
    h.manager
        .switch_to("local", never_prepared())
        .await
        .unwrap();
    let once = ["Starting", "Disconnected"];
    assert_eq!(h.events.told(), [once, once].concat());
    assert!(!torn_down.load(Ordering::Relaxed));
}

#[tokio::test]
async fn a_lost_remote_is_connected_anew_and_says_so_from_the_start() {
    let lost = StubConnection {
        starts: CoreStatus::Disconnected,
        ..StubConnection::of_kind("a", ConnectionKind::Remote, Arc::default())
    };
    let h = harness(Box::new(lost), None);
    knows(&h.manager, "a");
    h.manager.start().await;
    let manager = Arc::new(h.manager);
    let held = HeldConnection::new("a");
    let switching = begin_switch(&manager, &held);
    held.began.notified().await;
    let told = ["Starting", "Disconnected", "Starting"];
    assert_eq!(h.events.told(), told);
    held.go_on.notify_one();
    switching.await.unwrap().unwrap();
    assert_eq!(h.events.told()[3..], ["a", "Ready"]);
}

#[cfg(unix)]
const A_CORE_THAT_NEVER_ANSWERS: &str = r#"
mkdir -p "$1/.quiver" && mkfifo "$1/.quiver/alive" "$1/.quiver/never"
cat > "$1/quiver" <<'CORE'
#!/bin/sh
exec 3> "$QUIVER_HOME/alive"
echo up >&3
exec cat "$QUIVER_HOME/never"
CORE
chmod +x "$1/quiver"
"#;

#[cfg(unix)]
fn watch_the_life_of(
    alive: std::path::PathBuf,
    is_up: oneshot::Sender<()>,
) -> JoinHandle<String> {
    use std::io::{BufRead as _, BufReader, Read as _};

    tokio::task::spawn_blocking(move || {
        let mut core = BufReader::new(std::fs::File::open(alive).unwrap());
        let mut said = String::new();
        core.read_line(&mut said).unwrap();
        is_up.send(()).unwrap();
        core.read_to_string(&mut said).unwrap();
        said
    })
}

#[cfg(unix)]
#[tokio::test]
async fn a_core_started_for_a_switch_that_is_dropped_ends_with_it() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().to_str().unwrap();
    let made = std::process::Command::new("sh")
        .args(["-c", A_CORE_THAT_NEVER_ANSWERS, "sh", place])
        .status();
    assert!(made.unwrap().success());
    let (tell, is_up) = oneshot::channel();
    let life = watch_the_life_of(folder.path().join(".quiver/alive"), tell);
    let h = harness(
        StubConnection::boxed_of_kind("a", ConnectionKind::Remote),
        None,
    );
    h.manager.start().await;
    let config = LocalConfig::new(Some(place), Some(folder.path().join("quiver")));
    let local = crate::local::LocalConnection::new(config);
    let manager = Arc::new(h.manager);
    let switching = tokio::spawn({
        let manager = Arc::clone(&manager);
        async move {
            manager
                .switch_to("local", async { Ok(Box::new(local) as _) })
                .await
        }
    });
    is_up.await.unwrap();

    let back = manager.switch_to("a", never_prepared()).await;

    assert!(matches!(back, Ok(None)));
    assert!(is_superseded(&switching.await.unwrap()));
    assert_eq!(life.await.unwrap(), "up\n", "its end closes the pipe");
}
