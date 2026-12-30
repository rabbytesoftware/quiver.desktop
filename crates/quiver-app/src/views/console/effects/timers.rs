use std::time::Duration;

use gpui::Context;
use quiver_state::console::TimerKind;

use crate::views::console::ConsoleDock;

impl ConsoleDock {
    pub(super) fn start_timer(
        &mut self,
        kind: TimerKind,
        milliseconds: u64,
        cx: &mut Context<Self>,
    ) {
        let elapsed = cx
            .background_executor()
            .timer(Duration::from_millis(milliseconds));
        let waiting = cx.spawn(async move |dock, cx| {
            elapsed.await;
            let told = dock.update(cx, |dock, cx| {
                dock.timers.remove(&kind);
                let effects = dock.controller.timer_elapsed(kind);
                dock.run_effects(effects, cx);
            });
            if told.is_err() {
                log::debug!("the console was gone before its {kind:?} timer rang");
            }
        });
        self.timers.insert(kind, waiting);
    }
}
