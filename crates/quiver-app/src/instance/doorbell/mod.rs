mod answering;
mod line;
mod ringing;

pub(super) use answering::answer;
pub use answering::Call;
pub(super) use line::Doorbell;
pub(super) use ringing::ring;

use std::io;
use std::path::Path;
use std::time::Duration;

use quiver_platform::instance::doorbell_address;
#[cfg(unix)]
use quiver_platform::instance::make_doorbell_folder;

const WORD: &[u8; 7] = b"forward";
const ANSWER: &[u8; 4] = b"came";
const ONE_VISIT: Duration = Duration::from_secs(2);

pub(super) fn hang(folder: &Path) -> io::Result<Doorbell> {
    #[cfg(unix)]
    make_doorbell_folder()?;
    Doorbell::hang(&doorbell_address(folder)?)
}

#[cfg(test)]
mod tests;
