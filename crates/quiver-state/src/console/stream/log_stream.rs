use super::{stream_path, StreamAction};
use crate::console::entries::StreamState;

pub const RECONNECT_BASE_MS: u64 = 1000;
pub const RECONNECT_MAX_MS: u64 = 30_000;

#[derive(Debug, Default)]
pub struct LogStream {
    active: bool,
    generation: u64,
    delay_ms: u64,
    waiting: bool,
    socket_open: bool,
    retrying: bool,
}

impl LogStream {
    pub fn running(&self) -> bool {
        self.active
    }

    pub fn start(
        &mut self,
        cursor: Option<u64>,
    ) -> Vec<StreamAction> {
        if self.active {
            return vec![];
        }
        self.active = true;
        self.retrying = false;
        self.delay_ms = RECONNECT_BASE_MS;
        self.connect(cursor)
    }

    pub fn stop(&mut self) -> Vec<StreamAction> {
        if !self.active {
            return vec![];
        }
        self.active = false;
        let mut actions = self.release();
        actions.push(StreamAction::State(StreamState::Idle));
        actions
    }

    fn release(&mut self) -> Vec<StreamAction> {
        let mut actions = Vec::new();
        if self.waiting {
            actions.push(StreamAction::CancelWait);
            self.waiting = false;
        }
        if self.socket_open {
            actions.push(StreamAction::Close {
                attempt: self.generation,
            });
            self.socket_open = false;
        }
        self.generation += 1;
        actions
    }

    fn connect(
        &mut self,
        cursor: Option<u64>,
    ) -> Vec<StreamAction> {
        self.generation += 1;
        self.socket_open = true;
        vec![
            StreamAction::State(if self.retrying {
                StreamState::Reconnecting
            } else {
                StreamState::Connecting
            }),
            StreamAction::Open {
                path: stream_path(cursor),
                attempt: self.generation,
            },
        ]
    }

    pub fn on_open(
        &mut self,
        attempt: u64,
    ) -> Vec<StreamAction> {
        if attempt != self.generation {
            return vec![];
        }
        self.delay_ms = RECONNECT_BASE_MS;
        vec![StreamAction::State(StreamState::Live)]
    }

    pub fn accepts(
        &self,
        attempt: u64,
    ) -> bool {
        attempt == self.generation
    }

    pub fn on_close(
        &mut self,
        attempt: u64,
    ) -> Vec<StreamAction> {
        if attempt != self.generation || !self.active {
            return vec![];
        }
        self.socket_open = false;
        self.retrying = true;
        self.waiting = true;
        let wait = self.delay_ms;
        self.delay_ms = (self.delay_ms * 2).min(RECONNECT_MAX_MS);
        vec![
            StreamAction::State(StreamState::Reconnecting),
            StreamAction::Wait { ms: wait },
        ]
    }

    pub fn on_timer(
        &mut self,
        cursor: Option<u64>,
    ) -> Vec<StreamAction> {
        self.waiting = false;
        if self.active {
            self.connect(cursor)
        } else {
            vec![]
        }
    }
}
