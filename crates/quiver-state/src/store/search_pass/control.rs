use tokio::task::AbortHandle;

use crate::search::SearchAsk;

#[derive(Default)]
pub(super) struct Control {
    pub(super) ask: SearchAsk,
    pub(super) idle: Option<AbortHandle>,
    pub(super) safety: Option<AbortHandle>,
    pub(super) socket: Option<(u64, AbortHandle)>,
    pub(super) next_socket: u64,
    pub(super) query_generation: u64,
    pub(super) pass_generation: u64,
    pub(super) disposed: bool,
}

impl Control {
    pub(super) fn clear_idle(&mut self) {
        if let Some(timer) = self.idle.take() {
            timer.abort();
        }
    }

    pub(super) fn clear_safety(&mut self) {
        if let Some(timer) = self.safety.take() {
            timer.abort();
        }
    }

    pub(super) fn stop_pass(&mut self) {
        self.clear_safety();
        if let Some((_, reader)) = self.socket.take() {
            reader.abort();
        }
    }

    pub(super) fn cancel_pass(&mut self) {
        self.pass_generation += 1;
        self.clear_idle();
        self.stop_pass();
    }

    pub(super) fn cancel_all(&mut self) {
        self.query_generation += 1;
        self.cancel_pass();
    }

    pub(super) fn is_asked(
        &self,
        generation: u64,
    ) -> bool {
        !self.disposed && self.query_generation == generation
    }

    pub(super) fn is_current(
        &self,
        generation: u64,
    ) -> bool {
        !self.disposed && self.pass_generation == generation
    }

    pub(super) fn reads(
        &self,
        socket: u64,
        generation: u64,
    ) -> bool {
        let is_the_same = self.socket.as_ref().is_some_and(|(id, _)| *id == socket);
        is_the_same && self.is_current(generation)
    }
}
