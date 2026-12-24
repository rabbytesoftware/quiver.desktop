use gpui::Context;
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
        let (frames, mut arriving) = unbounded_channel::<Option<String>>();
        let on_the_runtime = model.handle().enter();
        let subscription = model.services.ws.subscribe(path, move |value| {
            let frame = (!is_reconnect_sentinel(value)).then(|| value.to_string());
            if frames.send(frame).is_err() {
                log::debug!("a line of the console's log came after its stream was closed");
            }
        });
        drop(on_the_runtime);
        let reading = cx.spawn(async move |dock, cx| {
            let opened = dock.update(cx, |dock, _| dock.controller.stream_opened(attempt));
            let mut is_shown = opened.is_ok();
            while is_shown {
                let Some(frame) = arriving.recv().await else {
                    return;
                };
                let told = dock.update(cx, |dock, cx| dock.take_frame(attempt, frame, cx));
                is_shown = told.is_ok();
            }
        });
        self.streams.insert(attempt, (subscription, reading));
    }

    fn take_frame(
        &mut self,
        attempt: u64,
        frame: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let effects = match frame {
            Some(text) => self.controller.stream_message(attempt, &text),
            None => self.controller.stream_closed(attempt),
        };
        self.run_effects(effects, cx);
    }
}
