use std::sync::mpsc::{channel, Sender};

use gpui::{Entity, TestAppContext, VisualTestContext};
use quiver_state::saved_settings::in_memory_settings;
use tokio::io::AsyncReadExt;
use tokio::net::UnixListener;
use tokio::runtime::{Builder, Handle};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

use super::rig::{Rig, NOW};
use crate::demo::testing::local_socket;
use crate::views::console::ConsoleDock;
use crate::views::starting::testing::core_app_on;

fn lines_asked_of(listener: UnixListener) -> UnboundedReceiver<String> {
    let (tell, asked) = unbounded_channel();
    tokio::spawn(async move {
        while let Ok((mut connection, _)) = listener.accept().await {
            let mut request = Vec::new();
            while !request.ends_with(b"\"}") {
                assert_ne!(connection.read_buf(&mut request).await.unwrap(), 0);
            }
            let request = String::from_utf8(request).unwrap();
            let (_, body) = request.split_once("\r\n\r\n").unwrap();
            tell.send(body.to_owned()).unwrap();
        }
    });
    asked
}

fn held(the_only_worker: &Handle) -> Sender<()> {
    let (let_go, wait) = channel();
    let (tell, is_held) = channel();
    the_only_worker.spawn(async move {
        tell.send(()).unwrap();
        wait.recv().unwrap();
    });
    is_held.recv().unwrap();
    let_go
}

fn submit(
    dock: &Entity<ConsoleDock>,
    line: &str,
    cx: &mut VisualTestContext,
) {
    dock.update(cx, |dock, cx| {
        let started = dock.controller.submit(line, NOW).unwrap();
        dock.run_effects(started, cx);
    });
}

#[gpui::test]
async fn a_command_cancelled_before_it_started_never_reaches_the_core(cx: &mut TestAppContext) {
    let in_their_order = Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build();
    let runtime = in_their_order.unwrap();
    let (app, _core) = core_app_on(runtime, in_memory_settings(), cx);
    let socket = local_socket(cx);
    let runtime = app.read_with(cx, |model, _| model.handle().clone());
    let mut asked = {
        let _on_the_runtime = runtime.enter();
        lines_asked_of(UnixListener::bind(socket).unwrap())
    };
    let rig = Rig::of(app, cx);
    let let_go = held(&runtime);
    submit(&rig.dock, "first", rig.cx);
    rig.dock.update(rig.cx, |dock, cx| {
        let cancelled = dock.controller.cancel_running();
        dock.run_effects(cancelled, cx);
    });
    submit(&rig.dock, "second", rig.cx);
    let_go.send(()).unwrap();
    assert_eq!(asked.recv().await.unwrap(), r#"{"line":"second"}"#);
    submit(&rig.dock, "third", rig.cx);
    assert_eq!(asked.recv().await.unwrap(), r#"{"line":"third"}"#);
}
