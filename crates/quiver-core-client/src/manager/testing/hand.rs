use std::sync::{Arc, Mutex};

use tokio::sync::mpsc::UnboundedSender;

use super::Tick;

pub(in crate::manager) struct Hand {
    pub ticks: UnboundedSender<Tick>,
    pub waits: Arc<Mutex<Vec<u64>>>,
}

impl Hand {
    pub fn tick(
        &self,
        ticks: &[Tick],
    ) {
        for tick in ticks {
            self.ticks.send(*tick).unwrap();
        }
    }
}
