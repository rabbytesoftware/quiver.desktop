use std::sync::Arc;

use crate::transport::Transport;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalHost {
    #[cfg(unix)]
    Unix(String),
    #[cfg(windows)]
    Pipe(String),
}

impl LocalHost {
    #[cfg_attr(windows, allow(unused_variables))]
    pub fn host_arg(
        &self,
        dev_override_active: bool,
    ) -> String {
        match self {
            #[cfg(unix)]
            Self::Unix(path) => {
                if dev_override_active {
                    format!("unix://{path}")
                } else {
                    "unix://".into()
                }
            }
            #[cfg(windows)]
            Self::Pipe(name) => format!("npipe://{name}"),
        }
    }
}

#[cfg(windows)]
pub const LOCAL_PIPE_NAME: &str = "quiver";

pub(super) fn dev_quiver_home(
    manifest_dir: &str,
    is_debug_build: bool,
) -> Option<std::path::PathBuf> {
    is_debug_build.then(|| std::path::Path::new(manifest_dir).join(".quiver"))
}

#[cfg(unix)]
fn dev_socket_override(
    manifest_dir: &str,
    is_debug_build: bool,
) -> Option<std::path::PathBuf> {
    use std::hash::{Hash, Hasher};

    if !is_debug_build {
        return None;
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    manifest_dir.hash(&mut hasher);
    Some(std::env::temp_dir().join(format!("quiver-dev-{:016x}.sock", hasher.finish())))
}

#[cfg(windows)]
fn dev_pipe_name(
    manifest_dir: &str,
    is_debug_build: bool,
) -> Option<String> {
    use std::hash::{Hash, Hasher};

    if !is_debug_build {
        return None;
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    manifest_dir.hash(&mut hasher);
    Some(format!("quiver-dev-{:016x}", hasher.finish()))
}

#[cfg(unix)]
fn default_socket_path(dev_checkout: Option<&str>) -> String {
    if let Some(path) = dev_checkout.and_then(|dir| dev_socket_override(dir, true)) {
        return path.to_string_lossy().into_owned();
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    format!("{}/.quiver/quiver.sock", home)
}

#[cfg(unix)]
pub(super) fn local_host(dev_checkout: Option<&str>) -> LocalHost {
    LocalHost::Unix(default_socket_path(dev_checkout))
}

#[cfg(windows)]
pub(super) fn local_host(dev_checkout: Option<&str>) -> LocalHost {
    let name = dev_checkout
        .and_then(|dir| dev_pipe_name(dir, true))
        .unwrap_or_else(|| LOCAL_PIPE_NAME.to_string());
    LocalHost::Pipe(name)
}

#[cfg(unix)]
pub(super) fn transport_for(host: &LocalHost) -> Arc<dyn Transport> {
    match host {
        LocalHost::Unix(path) => Arc::new(crate::transport::unix::UnixTransport::new(path.clone())),
    }
}

#[cfg(windows)]
pub(super) fn transport_for(host: &LocalHost) -> Arc<dyn Transport> {
    match host {
        LocalHost::Pipe(name) => Arc::new(crate::transport::pipe::PipeTransport::new(name)),
    }
}

#[cfg(test)]
mod tests;
