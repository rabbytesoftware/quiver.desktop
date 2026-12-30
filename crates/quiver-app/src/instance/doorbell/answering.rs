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
        if let Err(error) = answer_one(&mut bell, &called).await {
            log::warn!("a second start wasn't heard: {error}");
            sleep(AFTER_AN_ERROR).await;
        }
    }
}

async fn answer_one(
    bell: &mut Doorbell,
    called: &UnboundedSender<Call>,
) -> io::Result<()> {
    let visitor = bell.next_visitor().await?;
    match timeout(ONE_VISIT, hear(visitor, called)).await {
        Ok(Ok(())) => {}
        Ok(Err(error)) => log::debug!("a second start left early: {error}"),
        Err(_) => log::debug!("a second start stayed too long"),
    }
    Ok(())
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
