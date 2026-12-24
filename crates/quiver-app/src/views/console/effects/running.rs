use gpui::{AsyncApp, Context, WeakEntity, Window};
use quiver_core_client::console::EXEC_DEADLINE;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

use super::lines::Lines;
use crate::views::console::ConsoleDock;

pub(in crate::views::console) fn exec_id(run: u64) -> String {
    format!("native-console-{run}")
}

impl ConsoleDock {
    pub(in crate::views::console) fn run_line(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let line = self.input.read(cx).value();
        let Some(effects) = self.controller.submit(&line, (self.now_ms)()) else {
            return;
        };
        self.write(String::new(), window, cx);
        self.run_effects(effects, cx);
    }

    pub(super) fn start_command(
        &mut self,
        run: u64,
        line: String,
        cx: &mut Context<Self>,
    ) {
        let model = self.app.read(cx);
        let (frames, arriving) = unbounded_channel();
        let (running, manager) = (self.running.clone(), model.services.manager.clone());
        let runtime = model.handle().clone();
        let transport = runtime.spawn(async move { manager.transport().await });
        let reading = cx.spawn(async move |dock, cx| {
            match transport.await {
                Ok(transport) => {
                    let _on_the_runtime = runtime.enter();
                    running.start(exec_id(run), transport, line, Lines(frames), EXEC_DEADLINE);
                }
                Err(err) => {
                    log::warn!("a command of the console could not be started: {err}");
                    drop(frames);
                }
            }
            show_output(run, arriving, dock, cx).await;
        });
        self.commands.insert(run, reading);
    }
}

async fn show_output(
    run: u64,
    mut arriving: UnboundedReceiver<String>,
    dock: WeakEntity<ConsoleDock>,
    cx: &mut AsyncApp,
) {
    while let Some(frame) = arriving.recv().await {
        let told = dock.update(cx, |dock, cx| {
            dock.controller.exec_frame(run, &frame);
            cx.notify();
        });
        if told.is_err() {
            return;
        }
    }
    let told = dock.update(cx, |dock, cx| {
        dock.controller.exec_closed(run);
        dock.commands.remove(&run);
        cx.notify();
    });
    if told.is_err() {
        log::debug!("the console was gone before its command ended");
    }
}
