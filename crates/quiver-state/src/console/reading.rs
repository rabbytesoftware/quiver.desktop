use super::stream::{RECONNECT_BASE_MS, RECONNECT_MAX_MS};

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Reading {
    newest: u64,
    wait_ms: Option<u64>,
}

impl Reading {
    pub(super) fn begin(&mut self) -> u64 {
        self.newest += 1;
        self.newest
    }

    pub(super) fn newest(&self) -> u64 {
        self.newest
    }

    pub(super) fn is_newest(
        &self,
        number: u64,
    ) -> bool {
        self.newest == number
    }

    pub(super) fn has_failed(&self) -> bool {
        self.wait_ms.is_some()
    }

    pub(super) fn wait_longer(&mut self) -> u64 {
        let doubled = |waited: u64| (waited * 2).min(RECONNECT_MAX_MS);
        let wait = self.wait_ms.map_or(RECONNECT_BASE_MS, doubled);
        *self.wait_ms.insert(wait)
    }

    pub(super) fn succeed(&mut self) {
        self.wait_ms = None;
    }

    pub(super) fn end(&mut self) {
        self.newest += 1;
        self.wait_ms = None;
    }
}
