mod fake_launcher;
mod launched;
mod no_upstream;

use std::sync::Arc;

use quiver_arrow_host::ArrowHosts;

use self::no_upstream::NoUpstream;
use crate::services::ArrowWindows;

pub use self::fake_launcher::FakeLauncher;

pub fn fake_windows() -> (ArrowWindows, Arc<FakeLauncher>) {
    let launcher = Arc::new(FakeLauncher::default());
    let hosts = Arc::new(ArrowHosts::new());
    let windows = ArrowWindows::new(launcher.clone(), hosts, Arc::new(NoUpstream));
    (windows, launcher)
}
