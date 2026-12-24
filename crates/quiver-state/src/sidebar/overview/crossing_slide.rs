use super::CrossingStage;

#[derive(Clone, Debug, PartialEq)]
pub struct CrossingSlide {
    pub from: String,
    pub to: String,
    pub stage: CrossingStage,
}

impl CrossingSlide {
    pub fn beside(
        &self,
        host: &str,
    ) -> &str {
        match self.from == host {
            true => &self.to,
            false => &self.from,
        }
    }

    pub fn moves_by_itself(&self) -> bool {
        !matches!(self.stage, CrossingStage::Held(_))
    }

    pub(super) fn going(
        from: &str,
        to: &str,
    ) -> Self {
        Self {
            from: from.to_owned(),
            to: to.to_owned(),
            stage: CrossingStage::Going,
        }
    }
}
