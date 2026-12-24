use super::core_process::CoreProcess;
use super::known_phase::KnownPhase;

pub(super) struct HeldCore {
    pub process: Box<dyn CoreProcess>,
    pub phase: KnownPhase,
}

impl HeldCore {
    pub fn just_started(process: Box<dyn CoreProcess>) -> Self {
        Self {
            process,
            phase: KnownPhase::default(),
        }
    }
}
