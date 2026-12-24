use tokio::runtime::Handle;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

pub fn asked_to_end(runtime: &Handle) -> UnboundedReceiver<()> {
    let (asked, receiver) = unbounded_channel();
    runtime.spawn(async move {
        if let Err(error) = signal().await {
            log::warn!("Quiver cannot hear termination signals: {error}");
            return;
        }
        asked.send(()).ok();
    });
    receiver
}

#[cfg(unix)]
async fn signal() -> std::io::Result<()> {
    use tokio::signal::unix::{signal, SignalKind};
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut hang_up = signal(SignalKind::hangup())?;
    tokio::select! {
        _ = terminate.recv() => {}
        _ = interrupt.recv() => {}
        _ = hang_up.recv() => {}
    }
    Ok(())
}

#[cfg(windows)]
async fn signal() -> std::io::Result<()> {
    use tokio::signal::windows::{ctrl_break, ctrl_c, ctrl_close, ctrl_shutdown};
    let mut interrupt = ctrl_c()?;
    let mut stop = ctrl_break()?;
    let mut console_closed = ctrl_close()?;
    let mut shut_down = ctrl_shutdown()?;
    tokio::select! {
        _ = interrupt.recv() => {}
        _ = stop.recv() => {}
        _ = console_closed.recv() => {}
        _ = shut_down.recv() => {}
    }
    Ok(())
}
