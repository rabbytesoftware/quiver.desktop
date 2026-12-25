use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash as _, Hasher as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[cfg(windows)]
use crate::transport::pipe::PipeTransport;
#[cfg(unix)]
use crate::transport::unix::UnixTransport;
use crate::transport::Transport;

#[cfg(unix)]
const SOCKET: &str = "unix://";
const FOLDER_OF_A_CHECKOUT: &str = ".quiver";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalHost {
    #[cfg(unix)]
    Unix(String),
    #[cfg(windows)]
    Pipe(String),
}

impl LocalHost {
    pub(super) fn address(&self) -> String {
        match self {
            #[cfg(unix)]
            Self::Unix(path) => format!("{SOCKET}{path}"),
            #[cfg(windows)]
            Self::Pipe(name) => format!("npipe://{name}"),
        }
    }

    pub(super) fn address_core_would_take(&self) -> String {
        match self {
            #[cfg(unix)]
            Self::Unix(_) => SOCKET.to_owned(),
            #[cfg(windows)]
            Self::Pipe(_) => self.address(),
        }
    }
}

#[cfg(windows)]
pub const LOCAL_PIPE_NAME: &str = "quiver";

pub(super) fn dev_quiver_home(dev_checkout: &str) -> PathBuf {
    Path::new(dev_checkout).join(FOLDER_OF_A_CHECKOUT)
}

fn dev_name(dev_checkout: &str) -> String {
    let mut hasher = DefaultHasher::new();
    dev_checkout.hash(&mut hasher);
    format!("quiver-dev-{:016x}", hasher.finish())
}

#[cfg(unix)]
fn dev_socket(dev_checkout: &str) -> String {
    let name = format!("{}.sock", dev_name(dev_checkout));
    let path = std::env::temp_dir().join(name);
    path.to_string_lossy().into_owned()
}

#[cfg(unix)]
fn socket_of_core() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    format!("{home}/.quiver/quiver.sock")
}

#[cfg(unix)]
pub(super) fn local_host(dev_checkout: Option<&str>) -> LocalHost {
    LocalHost::Unix(dev_checkout.map_or_else(socket_of_core, dev_socket))
}

#[cfg(windows)]
pub(super) fn local_host(dev_checkout: Option<&str>) -> LocalHost {
    LocalHost::Pipe(dev_checkout.map_or_else(|| LOCAL_PIPE_NAME.to_owned(), dev_name))
}

#[cfg(unix)]
pub(super) fn transport_for(host: &LocalHost) -> Arc<dyn Transport> {
    match host {
        LocalHost::Unix(path) => Arc::new(UnixTransport::new(path.clone())),
    }
}

#[cfg(windows)]
pub(super) fn transport_for(host: &LocalHost) -> Arc<dyn Transport> {
    match host {
        LocalHost::Pipe(name) => Arc::new(PipeTransport::new(name)),
    }
}

#[cfg(test)]
mod tests;
