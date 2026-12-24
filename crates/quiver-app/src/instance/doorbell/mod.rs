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

const WORD: &[u8; 7] = b"forward";
const ANSWER: &[u8; 4] = b"came";
const ONE_VISIT: Duration = Duration::from_secs(2);

pub(super) fn hang(folder: &Path) -> io::Result<Doorbell> {
    let address = doorbell_address(folder)
        .ok_or_else(|| io::Error::other("there is no folder only this user can enter"))?;
    Doorbell::hang(&address)
}

#[cfg(test)]
mod tests;
