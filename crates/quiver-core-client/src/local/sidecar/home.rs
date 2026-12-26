use std::path::{Path, PathBuf};

pub(super) fn resolve_binary_path(quiver_home: &Path) -> Option<PathBuf> {
    let bin_name = if cfg!(windows) {
        "quiver.exe"
    } else {
        "quiver"
    };
    let candidate = quiver_home.join("self").join(bin_name);
    candidate.exists().then_some(candidate)
}

pub(super) fn quiver_home_dir() -> PathBuf {
    if let Ok(home) = std::env::var("QUIVER_HOME") {
        if !home.is_empty() {
            return PathBuf::from(home);
        }
    }
    platform_default_home()
}

pub(super) fn effective_home(dev_home: Option<&Path>) -> PathBuf {
    dev_home
        .map(Path::to_path_buf)
        .unwrap_or_else(quiver_home_dir)
}

#[cfg(unix)]
fn platform_default_home() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(home).join(".quiver")
}

#[cfg(windows)]
fn platform_default_home() -> PathBuf {
    let user = std::env::var("USERNAME").unwrap_or_else(|_| "unknown".into());
    PathBuf::from(format!(r"C:\Users\{user}\Documents\.quiver"))
}

#[cfg(test)]
mod tests;
