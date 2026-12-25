use std::io;
use std::process::ExitStatus;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::process::{Child, Command};
use tokio::time::sleep;

use super::CoreProcess;
use crate::local::sidecar::process::{log_end, log_output};
use crate::local::sidecar::LOOK_AGAIN;

#[derive(Clone)]
pub(super) struct RunningCore {
    child: Arc<Mutex<Child>>,
}

impl RunningCore {
    pub fn start(mut command: Command) -> io::Result<Self> {
        let mut child = command.spawn()?;
        log::info!("[local] started quiver.core {}", name_of(&child));
        log_output(child.stdout.take(), child.stderr.take());
        let core = Self {
            child: Arc::new(Mutex::new(child)),
        };
        let watched = core.clone();
        tokio::spawn(async move { watched.until_ended().await.as_ref().map(log_end) });
        Ok(core)
    }

    async fn until_ended(&self) -> Option<ExitStatus> {
        loop {
            match self.lock().try_wait() {
                Ok(None) => {}
                Ok(status) => return status,
                Err(error) => {
                    log::warn!("[local] the end of quiver.core is not known: {error}");
                    return None;
                }
            }
            sleep(LOOK_AGAIN).await;
        }
    }

    fn lock(&self) -> MutexGuard<'_, Child> {
        self.child.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl CoreProcess for RunningCore {
    fn is_running(&mut self) -> bool {
        match self.lock().try_wait() {
            Ok(ended) => ended.is_none(),
            Err(error) => {
                log::warn!("[local] whether quiver.core still runs is unknown: {error}");
                true
            }
        }
    }

    fn kill(&mut self) {
        let mut child = self.lock();
        let name = name_of(&child);
        match child.start_kill() {
            Ok(()) => log::info!("[local] killed quiver.core {name}"),
            Err(error) => log::warn!("[local] quiver.core {name} could not be killed: {error}"),
        }
    }
}

fn name_of(child: &Child) -> String {
    let id = child.id();
    id.map_or_else(|| "(ended)".to_owned(), |id| format!("(pid {id})"))
}

#[cfg(test)]
#[cfg(unix)]
mod tests {
    use std::process::Stdio;

    use super::*;

    fn shell(script: &str) -> Command {
        let mut command = Command::new("sh");
        command
            .args(["-c", script])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true);
        command
    }

    #[tokio::test]
    async fn an_end_is_seen_while_a_child_of_the_core_keeps_its_pipes_open() {
        let mut core = RunningCore::start(shell("exec 3<&0; cat <&3 & exit 3")).unwrap();
        let status = core.until_ended().await.unwrap();
        assert_eq!(status.code(), Some(3));
        assert!(!core.is_running());
    }

    #[tokio::test]
    async fn a_core_runs_until_it_is_killed() {
        let mut core = RunningCore::start(shell("exec cat")).unwrap();
        assert!(core.is_running());
        core.kill();
        assert_eq!(core.until_ended().await.unwrap().code(), None);
    }
}
