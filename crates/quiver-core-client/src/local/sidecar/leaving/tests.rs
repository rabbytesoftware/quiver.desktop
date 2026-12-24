use std::collections::VecDeque;
use std::future::ready;
use std::pin::pin;
use std::process::Stdio;

use http::{Request, Response};
use tempfile::TempDir;
use tokio::io::AsyncReadExt as _;
use tokio::process::Command;

use super::*;
use crate::local::sidecar::SidecarManager;
use crate::local::LocalConfig;
use crate::transport::WsStream;
use crate::{Error, Result};

struct Answers {
    next: Mutex<VecDeque<bool>>,
    then: bool,
}

impl Answers {
    fn of(
        next: &[bool],
        then: bool,
    ) -> Self {
        Self {
            next: Mutex::new(next.iter().copied().collect()),
            then,
        }
    }
}

#[async_trait::async_trait]
impl Transport for Answers {
    async fn request(
        &self,
        _req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>> {
        let answers = self.next.lock().unwrap().pop_front();
        match answers.unwrap_or(self.then) {
            true => Ok(Response::new(Vec::new())),
            false => Err(Error::Connect("gone".into())),
        }
    }

    async fn open_ws(
        &self,
        _path: &str,
    ) -> Result<WsStream> {
        unreachable!("health is asked without a stream")
    }
}

fn a_running_core() -> Child {
    Command::new("cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap()
}

fn sidecar_with(core: Child) -> (SidecarManager, TempDir) {
    let folder = tempfile::tempdir().unwrap();
    let sidecar = SidecarManager::new(LocalConfig::new(folder.path().to_str(), None));
    sidecar.store(core);
    (sidecar, folder)
}

#[tokio::test]
async fn a_core_that_was_asked_to_leave_is_never_taken_for_one_that_runs() {
    let mut core = a_running_core();
    let until_dropped = core.stdin.take();
    let (sidecar, _folder) = sidecar_with(core);
    let answers = Answers::of(&[true, true, true], false);
    sidecar.reap(&answers).await;

    let again = sidecar.clone();
    let mut starting = pin!(again.ensure_running(&answers));
    tokio::select! {
        biased;
        started = &mut starting => panic!("{started:?}"),
        () = ready(()) => {}
    }
    drop(until_dropped);

    let started = starting.await.unwrap_err().to_string();
    assert!(started.contains("no quiver.core binary"), "{started}");
    assert!(answers.next.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_core_that_was_asked_to_leave_and_stays_is_ended() {
    let mut core = a_running_core();
    let _open = core.stdin.take();
    let mut life = core.stdout.take().unwrap();
    let (sidecar, _folder) = sidecar_with(core);
    let answers = Answers::of(&[], true);
    sidecar.reap(&answers).await;

    sidecar.leaving.finish(&answers).await;

    assert_eq!(life.read_to_end(&mut Vec::new()).await.unwrap(), 0);
    assert!(sidecar.leaving.lock().is_none());
}

#[tokio::test(start_paused = true)]
async fn a_core_that_is_silent_but_still_tidies_up_is_left_to_it() {
    let mut core = a_running_core();
    let until_dropped = core.stdin.take();
    let mut life = core.stdout.take().unwrap();
    let leaving = Leaving::default();
    leaving.watch(core);

    leaving.finish(&Answers::of(&[], false)).await;

    let mut said = [0; 1];
    tokio::select! {
        biased;
        ended = life.read(&mut said) => panic!("{ended:?}"),
        () = ready(()) => {}
    }
    drop(until_dropped);
}
