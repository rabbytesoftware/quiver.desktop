use super::CoreProcess;
use crate::local::sidecar::hearing::KnownCore;

pub(super) struct Successor {
    known: KnownCore,
    is_given_up: bool,
}

impl Successor {
    pub fn known_as(known: KnownCore) -> Self {
        Self {
            known,
            is_given_up: false,
        }
    }
}

impl CoreProcess for Successor {
    fn is_running(&mut self) -> bool {
        !self.is_given_up && !self.known.has_lost_its_socket()
    }

    fn kill(&mut self) {
        log::warn!("[local] a quiver.core that replaced ours can't be killed and is left");
        self.is_given_up = true;
    }
}
