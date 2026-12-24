use super::core_process::CoreProcess;
use super::phase::Phase;

pub(super) struct HeldCore {
    pub process: Box<dyn CoreProcess>,
    pub phase: Phase,
}

impl HeldCore {
    pub fn just_started(process: Box<dyn CoreProcess>) -> Self {
        Self {
            process,
            phase: Phase::default(),
        }
    }
}
