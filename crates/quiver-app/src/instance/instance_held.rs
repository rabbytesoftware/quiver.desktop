use std::io;
use std::path::{Path, PathBuf};

use quiver_platform::instance::InstanceLock;
use tokio::runtime::Handle;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

use super::doorbell::{self, Call};

#[derive(Debug)]
pub struct Instance {
    folder: PathBuf,
    _lock: InstanceLock,
}

impl Instance {
    pub(super) fn take(folder: &Path) -> io::Result<Option<Self>> {
        let lock = InstanceLock::take(folder)?;
        Ok(lock.map(|lock| Self {
            folder: folder.to_path_buf(),
            _lock: lock,
        }))
    }

    pub fn calls(
        &self,
        runtime: &Handle,
    ) -> UnboundedReceiver<Call> {
        let (called, calls) = unbounded_channel();
        let _in_runtime = runtime.enter();
        match doorbell::hang(&self.folder) {
            Ok(bell) => {
                runtime.spawn(doorbell::answer(bell, called));
            }
            Err(error) => log::warn!("a second start can't bring this window forward: {error}"),
        }
        calls
    }
}
