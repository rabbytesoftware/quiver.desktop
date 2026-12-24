use super::{Selected, Step};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selecting {
    pub origin: Selected,
    pub step: Step,
    pub reached: Selected,
}

impl Selecting {
    pub fn beginning(
        origin: Selected,
        step: Step,
    ) -> Self {
        Self {
            origin,
            step,
            reached: origin,
        }
    }

    pub fn reaching(
        self,
        other: Selected,
    ) -> Self {
        Self {
            reached: self.origin.reaching(other),
            ..self
        }
    }
}
