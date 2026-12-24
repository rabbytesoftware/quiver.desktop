use std::sync::Arc;

use gpui::Context;
use quiver_state::console::{parse_log_frame, LogFrame};
use quiver_state::core_api::{CoreApi, StreamEvent};
use serde_json::Value;
use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};

use crate::views::console::ConsoleDock;

impl ConsoleDock {
    pub(super) fn open_stream(
        &mut self,
        path: String,
        attempt: u64,
        cx: &mut Context<Self>,
    ) {
        let model = self.app.read(cx);
        let (frames, mut arriving) = unbounded_channel();
        let api = model.services.api.clone();
        model.handle().spawn(async move {
            tokio::select! {
                () = frames.closed() => {}
                () = read_the_log(api, &path, &frames) => {}
            }
        });
        let reading = cx.spawn(async move |dock, cx| {
            while let Some(frame) = arriving.recv().await {
                let told = dock.update(cx, |dock, cx| dock.take_frame(attempt, frame, cx));
                if told.is_err() {
                    return;
                }
            }
            let told = dock.update(cx, |dock, cx| dock.lose_stream(attempt, cx));
            if told.is_err() {
                log::debug!("the console was gone before its log was lost");
            }
        });
        self.streams.insert(attempt, reading);
    }

    fn take_frame(
        &mut self,
        attempt: u64,
        frame: LogFrame,
        cx: &mut Context<Self>,
    ) {
        self.controller.stream_opened(attempt);
        let effects = self.controller.stream_frame(attempt, frame);
        self.run_effects(effects, cx);
    }

    fn lose_stream(
        &mut self,
        attempt: u64,
        cx: &mut Context<Self>,
    ) {
        self.streams.remove(&attempt);
        let effects = self.controller.stream_closed(attempt);
        self.run_effects(effects, cx);
    }
}

async fn read_the_log(
    api: Arc<dyn CoreApi>,
    path: &str,
    frames: &UnboundedSender<LogFrame>,
) {
    let mut stream = match api.open_stream(path).await {
        Ok(stream) => stream,
        Err(err) => return log::warn!("the log of the console could not be opened: {err}"),
    };
    while let StreamEvent::Message(text) = stream.next().await {
        let frame = serde_json::from_str(&text).unwrap_or(Value::String(text));
        if frames.send(parse_log_frame(&frame)).is_err() {
            return;
        }
    }
}
