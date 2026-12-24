use super::successor::Successor;
use super::CoreProcess;
use crate::local::sidecar::hearing::{Heard, KnownCore, Starter};

pub(in crate::local::sidecar) struct HeldCore {
    pub process: Box<dyn CoreProcess>,
    pub known: KnownCore,
    is_a_successor: bool,
}

impl HeldCore {
    pub fn just_started(process: Box<dyn CoreProcess>) -> Self {
        Self {
            process,
            known: KnownCore::default(),
            is_a_successor: false,
        }
    }

    pub fn successor(heard: Heard) -> Self {
        let known = KnownCore::default();
        known.hear(heard);
        Self {
            process: Box::new(Successor::known_as(known.clone())),
            known,
            is_a_successor: true,
        }
    }

    pub fn may_be_asked(
        &self,
        named: Starter,
    ) -> bool {
        !self.is_a_successor || named == Starter::Ours
    }
}
