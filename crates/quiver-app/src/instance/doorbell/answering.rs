use std::io;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::oneshot;
use tokio::time::{sleep, timeout};

use super::{Doorbell, ANSWER, ONE_VISIT, WORD};

const AFTER_AN_ERROR: Duration = Duration::from_secs(1);

pub type Call = oneshot::Sender<()>;

pub(in crate::instance) async fn answer(
    mut bell: Doorbell,
    called: UnboundedSender<Call>,
) {
    while !called.is_closed() {
        let visitor = match bell.next_visitor().await {
            Ok(visitor) => visitor,
            Err(error) => {
                log::warn!("a second start wasn't heard: {error}");
                sleep(AFTER_AN_ERROR).await;
                continue;
            }
        };
        if let Ok(Err(error)) = timeout(ONE_VISIT, hear(visitor, &called)).await {
            log::debug!("a second start left early: {error}");
        }
    }
}

async fn hear(
    mut visitor: impl AsyncRead + AsyncWrite + Unpin,
    called: &UnboundedSender<Call>,
) -> io::Result<()> {
    let mut word = [0; WORD.len()];
    visitor.read_exact(&mut word).await?;
    if word != *WORD {
        return Ok(());
    }
    let (call, came) = oneshot::channel();
    if called.send(call).is_err() || came.await.is_err() {
        return Ok(());
    }
    visitor.write_all(ANSWER).await?;
    visitor.read(&mut word).await.map(drop)
}
