use super::stage::Stage;
use super::LaterClick;

#[derive(Default)]
pub(super) struct Progress {
    pub(super) later: LaterClick,
    pub(super) stage: Stage,
}

impl Progress {
    pub(super) fn can_be_joined(&self) -> bool {
        match self.stage {
            Stage::NotSent => true,
            Stage::Sent => self.later == LaterClick::None,
            Stage::Replaced => false,
        }
    }

    pub(super) fn is_over_after(
        &self,
        click: LaterClick,
    ) -> bool {
        self.stage == Stage::NotSent && self.later >= click
    }
}
