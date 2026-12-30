mod claim;
mod claiming;
mod data_folder;
mod doorbell;
mod instance_held;
mod start;
mod stuck;
mod visits;

pub use claim::Claim;
pub use doorbell::Call;
pub use instance_held::Instance;
pub use start::Start;
pub use stuck::say_stuck;
pub use visits::come_when_called;

use std::io;
use std::path::Path;
use std::time::Duration;

use quiver_platform::AppPaths;
use quiver_state::first_launch::DataFolder;

const PATIENCE: Duration = Duration::from_secs(10);
const PAUSE: Duration = Duration::from_millis(100);

#[must_use]
pub fn claim() -> Claim {
    match AppPaths::resolve() {
        Ok(paths) => claim_folder(paths.data_dir()),
        Err(error) => Claim {
            data_folder: DataFolder::InUse,
            start: Start::First(Err(io::Error::other(error))),
        },
    }
}

#[must_use]
pub fn claim_folder(folder: &Path) -> Claim {
    let data_folder = data_folder::look_into(folder);
    let start = claiming::settle(
        || Instance::take(folder),
        || doorbell::ring(folder),
        claiming::patience(PATIENCE, PAUSE),
    );
    Claim { data_folder, start }
}
