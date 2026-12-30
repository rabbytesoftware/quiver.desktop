mod signal;

use tokio::runtime::Handle;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use signal::Signal;

const CUT_SHORT: i32 = 1;

pub fn asked_to_end(runtime: &Handle) -> UnboundedReceiver<()> {
    let (asked, told) = unbounded_channel();
    let (heard, signals) = unbounded_channel();
    runtime.spawn(async move {
        if let Err(error) = listen(heard).await {
            log::warn!("Quiver cannot hear termination signals: {error}");
        }
    });
    runtime.spawn(pass_on(signals, asked, leave_at_once));
    told
}

fn leave_at_once() {
    log::logger().flush();
    std::process::exit(CUT_SHORT);
}

async fn pass_on(
    mut signals: UnboundedReceiver<Signal>,
    asked: UnboundedSender<()>,
    leave: impl FnOnce(),
) {
    if signals.recv().await.is_none() {
        return;
    }
    asked.send(()).ok();
    while let Some(signal) = signals.recv().await {
        if signal == Signal::End {
            return leave();
        }
    }
}

#[cfg(unix)]
async fn listen(heard: UnboundedSender<Signal>) -> std::io::Result<()> {
    use tokio::signal::unix::{signal, SignalKind};
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut hang_up = signal(SignalKind::hangup())?;
    loop {
        let signal = tokio::select! {
            _ = terminate.recv() => Signal::End,
            _ = interrupt.recv() => Signal::End,
            _ = hang_up.recv() => Signal::HangUp,
        };
        heard.send(signal).ok();
    }
}

#[cfg(windows)]
async fn listen(heard: UnboundedSender<Signal>) -> std::io::Result<()> {
    use tokio::signal::windows::{ctrl_break, ctrl_c, ctrl_close, ctrl_shutdown};
    let mut interrupt = ctrl_c()?;
    let mut stop = ctrl_break()?;
    let mut console_closed = ctrl_close()?;
    let mut shut_down = ctrl_shutdown()?;
    loop {
        let signal = tokio::select! {
            _ = interrupt.recv() => Signal::End,
            _ = stop.recv() => Signal::End,
            _ = console_closed.recv() => Signal::HangUp,
            _ = shut_down.recv() => Signal::HangUp,
        };
        heard.send(signal).ok();
    }
}

#[cfg(test)]
mod tests {
    use tokio::sync::oneshot;

    use super::*;

    #[tokio::test]
    async fn the_first_signal_asks_and_a_second_one_leaves() {
        let (heard, signals) = unbounded_channel();
        let (asked, mut told) = unbounded_channel();
        let (left, leaving) = oneshot::channel();
        let passing = tokio::spawn(pass_on(signals, asked, move || {
            left.send(()).unwrap();
        }));

        heard.send(Signal::End).unwrap();
        assert_eq!(told.recv().await, Some(()));
        assert!(!passing.is_finished());

        heard.send(Signal::End).unwrap();
        assert_eq!(leaving.await, Ok(()));
        assert_eq!(told.recv().await, None);
    }

    #[tokio::test]
    async fn a_terminal_that_hangs_up_after_the_first_signal_cuts_nothing_short() {
        let (heard, signals) = unbounded_channel();
        let (asked, mut told) = unbounded_channel();
        for signal in [Signal::HangUp, Signal::HangUp] {
            heard.send(signal).unwrap();
        }
        drop(heard);
        pass_on(signals, asked, || panic!("nobody asked to leave at once")).await;
        assert_eq!(told.recv().await, Some(()));
        assert_eq!(told.recv().await, None);
    }
}
