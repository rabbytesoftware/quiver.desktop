use super::successor::Successor;
use super::CoreProcess;
use crate::local::sidecar::hearing::{Heard, KnownCore};

pub(in crate::local::sidecar) struct HeldCore {
    pub process: Box<dyn CoreProcess>,
    pub known: KnownCore,
}

impl HeldCore {
    pub fn just_started(process: Box<dyn CoreProcess>) -> Self {
        Self {
            process,
            known: KnownCore::default(),
        }
    }

    pub fn successor(heard: Heard) -> Self {
        let known = KnownCore::default();
        known.hear(heard);
        Self {
            process: Box::new(Successor::known_as(known.clone())),
            known,
        }
    }
}
