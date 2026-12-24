use gpui::Context;
use quiver_state::console::{parse_log_frame, LogFrame};
use quiver_state::transport::ws_manager::is_reconnect_sentinel;
use tokio::sync::mpsc::unbounded_channel;

use crate::views::console::ConsoleDock;

impl ConsoleDock {
    pub(super) fn open_stream(
        &mut self,
        path: &str,
        attempt: u64,
        cx: &mut Context<Self>,
    ) {
        let model = self.app.read(cx);
        let (frames, mut arriving) = unbounded_channel::<Option<LogFrame>>();
        let on_the_runtime = model.handle().enter();
        let subscription = model.services.ws.subscribe(path, move |value| {
            let frame = (!is_reconnect_sentinel(value)).then(|| parse_log_frame(value));
            if frames.send(frame).is_err() {
                log::debug!("a line of the console's log came after its stream was closed");
            }
        });
        drop(on_the_runtime);
        let reading = cx.spawn(async move |dock, cx| {
            while let Some(frame) = arriving.recv().await {
                let told = dock.update(cx, |dock, cx| dock.take_frame(attempt, frame, cx));
                if told.is_err() {
                    return;
                }
            }
        });
        self.streams.insert(attempt, (subscription, reading));
    }

    fn take_frame(
        &mut self,
        attempt: u64,
        frame: Option<LogFrame>,
        cx: &mut Context<Self>,
    ) {
        let effects = match frame {
            Some(frame) => {
                self.controller.stream_opened(attempt);
                self.controller.stream_frame(attempt, frame)
            }
            None => {
                self.streams.remove(&attempt);
                self.controller.stream_closed(attempt)
            }
        };
        self.run_effects(effects, cx);
    }
}
