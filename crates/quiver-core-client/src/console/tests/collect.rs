use std::sync::{Arc, Mutex as StdMutex};

use crate::console::FrameSink;

pub(super) struct Collect(pub(super) Arc<StdMutex<Vec<String>>>);

impl FrameSink for Collect {
    fn send(
        &self,
        frame: String,
    ) {
        self.0.lock().unwrap().push(frame);
    }
}
