use super::commands::{Command, Reply};
use super::refusal::Refusal;
use super::{logs, screenshot, StateSnapshot};
use async_trait::async_trait;
use quiver_e2e::protocol::{Node, Tree};
use quiver_e2e::server::Driver;
use serde_json::Value;
use std::time::Duration;
use tokio::sync::{mpsc::UnboundedSender, oneshot, watch};
use tokio::time::Instant;

pub(super) const ENTER: &str = "enter";
const RETURN: &str = "Return";
const ANSWER_WITHIN: Duration = Duration::from_secs(5);
const FRAMES_UNTIL_SHOWN: usize = 2;

pub struct GpuiDriver {
    commands: UnboundedSender<Command>,
    state: StateSnapshot,
    frames: watch::Receiver<u64>,
    enters: watch::Receiver<u64>,
}

fn has_focus(id: &str) -> bool {
    quiver_ui::inspect::find(id).is_some_and(|node| node.state.contains("[focused]"))
}

impl GpuiDriver {
    pub fn new(
        commands: UnboundedSender<Command>,
        state: StateSnapshot,
        frames: watch::Receiver<u64>,
        enters: watch::Receiver<u64>,
    ) -> Self {
        Self {
            commands,
            state,
            frames,
            enters,
        }
    }

    async fn once_painted(
        &self,
        id: &str,
        act: impl Fn(Reply) -> Command,
    ) -> Result<(), String> {
        self.changes_shown(Some(id)).await?;
        let mut frames = self.frames.clone();
        let limit = Instant::now() + ANSWER_WITHIN;
        loop {
            frames.mark_unchanged();
            let reason = match self.ask(&act).await {
                Err(Refusal::NotThereYet(reason)) => reason,
                answer => return Ok(answer?),
            };
            let next = tokio::time::timeout_at(limit, frames.changed()).await;
            if !matches!(next, Ok(Ok(()))) {
                return Err(reason);
            }
        }
    }

    async fn changes_shown(
        &self,
        over: Option<&str>,
    ) -> Result<(), String> {
        for _ in 0..FRAMES_UNTIL_SHOWN {
            self.next_frame(over).await?;
        }
        Ok(())
    }

    async fn next_frame(
        &self,
        over: Option<&str>,
    ) -> Result<(), String> {
        let over = over.map(str::to_owned);
        let frame = self.ask(|reply| Command::NextFrame { over, reply });
        tokio::time::timeout(ANSWER_WITHIN, frame)
            .await
            .map_err(|_| "the window draws no frames".to_owned())??;
        Ok(())
    }

    async fn focus(
        &self,
        id: &str,
    ) -> Result<(), String> {
        self.click(id).await?;
        let mut frames = self.frames.clone();
        let focused = frames.wait_for(|_| has_focus(id));
        tokio::time::timeout(ANSWER_WITHIN, focused)
            .await
            .map_err(|_| format!("{id:?} never took the keyboard"))?
            .map_err(|_| "the app is shutting down".to_owned())?;
        self.next_frame(Some(id)).await
    }

    async fn enter(&self) -> Result<(), String> {
        let mut enters = self.enters.clone();
        enters.mark_unchanged();
        self.os_key(RETURN).await?;
        tokio::time::timeout(ANSWER_WITHIN, enters.changed())
            .await
            .map_err(|_| "Quiver never got the Return key".to_owned())?
            .map_err(|_| "the app is shutting down".to_owned())
    }

    async fn ask(
        &self,
        build: impl FnOnce(Reply) -> Command,
    ) -> Result<(), Refusal> {
        let (reply, answer) = oneshot::channel();
        self.commands
            .send(build(reply))
            .map_err(|_| "the app is shutting down".to_string())?;
        answer
            .await
            .map_err(|_| "the app dropped the command".to_string())?
    }
}

#[async_trait]
impl Driver for GpuiDriver {
    async fn tree(&self) -> Tree {
        let nodes = quiver_ui::inspect::snapshot()
            .into_iter()
            .map(|n| Node {
                id: n.id.to_string(),
                kind: n.kind.as_str().to_string(),
                label: n.label.to_string(),
                enabled: n.enabled,
                state: n.state.to_string(),
                x: n.x,
                y: n.y,
                w: n.w,
                h: n.h,
            })
            .collect();
        Tree {
            frame: quiver_ui::inspect::frame(),
            nodes,
        }
    }

    async fn click(
        &self,
        id: &str,
    ) -> Result<(), String> {
        self.once_painted(id, |reply| Command::Click {
            id: id.to_owned(),
            reply,
        })
        .await
    }

    async fn double_click(
        &self,
        id: &str,
    ) -> Result<(), String> {
        self.once_painted(id, |reply| Command::DoubleClick {
            id: id.to_owned(),
            reply,
        })
        .await
    }

    async fn hover(
        &self,
        id: &str,
    ) -> Result<(), String> {
        self.once_painted(id, |reply| Command::Hover {
            id: id.to_owned(),
            reply,
        })
        .await
    }

    async fn right_click(
        &self,
        id: &str,
    ) -> Result<(), String> {
        self.once_painted(id, |reply| Command::RightClick {
            id: id.to_owned(),
            reply,
        })
        .await
    }

    async fn os_key(
        &self,
        keys: &str,
    ) -> Result<(), String> {
        let keys = keys.to_string();
        tokio::task::spawn_blocking(move || super::os_mouse::key(&keys))
            .await
            .map_err(|e| e.to_string())?
    }

    async fn type_text(
        &self,
        id: Option<&str>,
        text: &str,
    ) -> Result<(), String> {
        if let Some(id) = id {
            self.focus(id).await?;
        }
        let text = text.to_string();
        Ok(self.ask(|reply| Command::Type { text, reply }).await?)
    }

    async fn key(
        &self,
        keys: &str,
    ) -> Result<(), String> {
        for chord in keys.split_whitespace() {
            if chord == ENTER {
                self.enter().await?;
                continue;
            }
            let chord = chord.to_owned();
            self.ask(|reply| Command::Key { chord, reply }).await?;
        }
        Ok(())
    }

    async fn scroll(
        &self,
        id: &str,
        dx: f32,
        dy: f32,
    ) -> Result<(), String> {
        self.once_painted(id, |reply| Command::Scroll {
            id: id.to_owned(),
            dx,
            dy,
            reply,
        })
        .await
    }

    async fn state(&self) -> Value {
        (self.state)()
    }

    async fn logs(
        &self,
        n: usize,
    ) -> Vec<String> {
        logs::recent(n)
    }

    async fn screenshot_png(&self) -> Result<Vec<u8>, String> {
        self.changes_shown(None).await?;
        tokio::task::spawn_blocking(screenshot::capture_window)
            .await
            .map_err(|e| e.to_string())?
    }

    async fn resize(
        &self,
        width: f32,
        height: f32,
    ) -> Result<(), String> {
        Ok(self
            .ask(|reply| Command::Resize {
                width,
                height,
                reply,
            })
            .await?)
    }
}
