use super::input;
use super::refusal::Refusal;
use gpui::{AnyWindowHandle, App, AsyncApp};
use tokio::sync::{mpsc::UnboundedReceiver, oneshot};

pub type Reply = oneshot::Sender<Result<(), Refusal>>;

pub enum Command {
    Click {
        id: String,
        reply: Reply,
    },
    DoubleClick {
        id: String,
        reply: Reply,
    },
    Hover {
        id: String,
        reply: Reply,
    },
    RightClick {
        id: String,
        reply: Reply,
    },
    Type {
        text: String,
        reply: Reply,
    },
    NextFrame {
        over: Option<String>,
        reply: Reply,
    },
    Key {
        chord: String,
        reply: Reply,
    },
    Scroll {
        id: String,
        dx: f32,
        dy: f32,
        reply: Reply,
    },
    Resize {
        width: f32,
        height: f32,
        reply: Reply,
    },
}

pub fn run(
    cx: &mut App,
    window: AnyWindowHandle,
    mut rx: UnboundedReceiver<Command>,
) {
    cx.spawn(async move |cx: &mut AsyncApp| {
        while let Some(command) = rx.recv().await {
            execute(cx, window, command);
        }
    })
    .detach();
}

fn execute(
    cx: &mut AsyncApp,
    window: AnyWindowHandle,
    command: Command,
) {
    let (result, reply) = match command {
        Command::Click { id, reply } => (input::click(&id), reply),
        Command::DoubleClick { id, reply } => (input::double_click(&id), reply),
        Command::Hover { id, reply } => (input::hover(&id), reply),
        Command::RightClick { id, reply } => (input::right_click(&id), reply),
        Command::Type { text, reply } => (
            input::type_text(cx, window, &text).map_err(Refusal::Failed),
            reply,
        ),
        Command::NextFrame { over, reply } => {
            let drawn = over.and_then(|id| input::window_over(cx, &id));
            return input::on_next_frame(cx, drawn.unwrap_or(window), reply);
        }
        Command::Key { chord, reply } => (
            input::press(cx, window, &chord).map_err(Refusal::Failed),
            reply,
        ),
        Command::Scroll { id, dx, dy, reply } => (input::scroll(&id, dx, dy), reply),
        Command::Resize {
            width,
            height,
            reply,
        } => (
            input::resize(cx, window, width, height).map_err(Refusal::Failed),
            reply,
        ),
    };
    let _ = reply.send(result);
}
