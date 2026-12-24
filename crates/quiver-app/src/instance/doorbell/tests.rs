use std::path::PathBuf;

use tempfile::TempDir;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

use super::line::reach;
use super::ringing::call;
use super::*;

struct Home {
    _folder: TempDir,
    address: PathBuf,
    calls: UnboundedReceiver<Call>,
}

#[cfg(unix)]
fn address_in(folder: &Path) -> PathBuf {
    folder.join("bell.sock")
}

#[cfg(windows)]
fn address_in(folder: &Path) -> PathBuf {
    doorbell_address(folder).unwrap()
}

fn at_home() -> Home {
    let folder = tempfile::tempdir().unwrap();
    let address = address_in(folder.path());
    let (called, calls) = unbounded_channel();
    tokio::spawn(answer(Doorbell::hang(&address).unwrap(), called));
    Home {
        _folder: folder,
        address,
        calls,
    }
}

#[tokio::test]
async fn a_ring_is_answered_once_the_window_came() {
    let mut home = at_home();
    let (rung, ()) = tokio::join!(call(&home.address), async {
        home.calls.recv().await.unwrap().send(()).unwrap();
    });
    assert!(rung.is_ok());
}

#[tokio::test]
async fn a_window_that_did_not_come_is_no_answer_and_the_next_ring_is_heard() {
    let mut home = at_home();
    let (rung, ()) = tokio::join!(call(&home.address), async {
        drop(home.calls.recv().await.unwrap());
    });
    assert!(rung.is_err());

    let (rung, ()) = tokio::join!(call(&home.address), async {
        home.calls.recv().await.unwrap().send(()).unwrap();
    });
    assert!(rung.is_ok());
}

#[tokio::test]
async fn any_other_word_does_nothing() {
    let mut home = at_home();
    let mut line = reach(&home.address).await.unwrap();
    line.write_all(b"destroy").await.unwrap();
    let mut heard = Vec::new();
    line.read_to_end(&mut heard).await.ok();
    assert_eq!(heard, Vec::<u8>::new());
    assert!(home.calls.try_recv().is_err());
}

#[tokio::test]
async fn nobody_answers_where_nobody_is() {
    let folder = tempfile::tempdir().unwrap();
    let address = address_in(folder.path());
    assert!(call(&address).await.is_err());
}

#[cfg(unix)]
#[tokio::test]
async fn what_a_crash_left_behind_is_replaced() {
    let folder = tempfile::tempdir().unwrap();
    let address = address_in(folder.path());
    drop(Doorbell::hang(&address).unwrap());
    assert!(address.exists());
    assert!(Doorbell::hang(&address).is_ok());
}
