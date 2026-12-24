use super::reply::Reply;
use crate::local::sidecar::core_slot::CoreSlot;
use crate::Result;

pub(super) struct Listener<'a> {
    cores: &'a [CoreSlot],
    heard: Reply,
}

impl<'a> Listener<'a> {
    pub fn beside(cores: &'a [CoreSlot]) -> Self {
        Self {
            cores,
            heard: Reply::Silent,
        }
    }

    pub fn hears<T>(
        mut self,
        answer: &Result<T>,
    ) {
        self.heard = match answer {
            Ok(_) => Reply::Good,
            Err(error) => Reply::of_error(error),
        };
    }
}

impl Drop for Listener<'_> {
    fn drop(&mut self) {
        for core in self.cores {
            core.hear(self.heard);
        }
    }
}
