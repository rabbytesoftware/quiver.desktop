use gpui::TestAppContext;
use quiver_state::saved_settings::in_memory_settings;
use tokio::io::AsyncReadExt;
use tokio::net::UnixListener;
use tokio::runtime::Builder;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

use super::rig::{Rig, NOW};
use crate::demo::testing::local_socket;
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
    rig.dock.update(rig.cx, |dock, cx| {
        let started = dock.controller.submit("first", NOW).unwrap();
        dock.run_effects(started, cx);
        let cancelled = dock.controller.cancel_running();
        dock.run_effects(cancelled, cx);
    });
    for (line, wanted) in [
        ("second", r#"{"line":"second"}"#),
        ("third", r#"{"line":"third"}"#),
    ] {
        rig.dock.update(rig.cx, |dock, cx| {
            let started = dock.controller.submit(line, NOW).unwrap();
            dock.run_effects(started, cx);
        });
        assert_eq!(asked.recv().await.unwrap(), wanted);
    }
}
