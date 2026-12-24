use futures_util::stream::SplitStream;
use futures_util::StreamExt as _;
use tokio::sync::oneshot;
use tokio_tungstenite::tungstenite::Message;

use super::FrameSink;
use crate::transport::WsStream;

pub(super) enum Ending {
    Cancelled,
    ByTheDaemon(Option<(u16, String)>),
}

pub(super) async fn read_to_the_end(
    mut read: SplitStream<WsStream>,
    mut cancelled: oneshot::Receiver<()>,
    on_message: &impl FrameSink,
) -> Ending {
    let mut said = None;
    loop {
        let message = tokio::select! {
            _ = &mut cancelled => return Ending::Cancelled,
            message = read.next() => message,
        };
        let Some(Ok(message)) = message else {
            return Ending::ByTheDaemon(said);
        };
        match message {
            Message::Text(text) => on_message.send(text),
            Message::Close(frame) => {
                said = frame.map(|frame| (u16::from(frame.code), frame.reason.to_string()));
            }
            _ => {}
        }
    }
}
