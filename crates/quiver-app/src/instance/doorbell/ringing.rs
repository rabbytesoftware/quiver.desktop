use std::io::{self, ErrorKind};
use std::path::Path;

use quiver_platform::instance::doorbell_address;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::runtime::Builder;
use tokio::time::timeout;

use super::line::reach;
use super::{ANSWER, ONE_VISIT, WORD};

pub(in crate::instance) fn ring(folder: &Path) -> bool {
    let Some(address) = doorbell_address(folder) else {
        return false;
    };
    ring_at(&address)
        .inspect_err(|error| log::debug!("the first Quiver didn't answer: {error}"))
        .is_ok()
}

fn ring_at(address: &Path) -> io::Result<()> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(async { timeout(ONE_VISIT, call(address)).await })?
}

pub(super) async fn call(address: &Path) -> io::Result<()> {
    let mut line = reach(address).await?;
    line.write_all(WORD).await?;
    let mut heard = [0; ANSWER.len()];
    line.read_exact(&mut heard).await?;
    if heard != *ANSWER {
        return Err(ErrorKind::InvalidData.into());
    }
    Ok(())
}
