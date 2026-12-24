use gpui::App;
use tokio::sync::mpsc::UnboundedReceiver;

use super::Call;
use crate::window::bring_main_forward;

pub fn come_when_called(
    mut calls: UnboundedReceiver<Call>,
    cx: &App,
) {
    cx.spawn(async move |cx| {
        while let Some(call) = calls.recv().await {
            if cx.update(come_forward).unwrap_or(false) {
                call.send(()).ok();
            }
        }
    })
    .detach();
}

fn come_forward(cx: &mut App) -> bool {
    cx.activate(true);
    bring_main_forward(cx)
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use tokio::sync::mpsc::unbounded_channel;
    use tokio::sync::oneshot;

    use super::*;

    #[gpui::test]
    fn without_a_window_nobody_is_told_it_came(cx: &mut TestAppContext) {
        let (called, calls) = unbounded_channel();
        let (call, mut came) = oneshot::channel();
        cx.update(|cx| come_when_called(calls, cx));
        called.send(call).unwrap();
        cx.run_until_parked();
        assert_eq!(came.try_recv(), Err(oneshot::error::TryRecvError::Closed));
    }
}
