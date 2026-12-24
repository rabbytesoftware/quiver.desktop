use quiver_state::console::{Step, TextPlace};

#[derive(Clone, Copy)]
pub(super) struct Pressed {
    pub letter: Option<TextPlace>,
    pub line: Option<TextPlace>,
    pub nearest: Option<TextPlace>,
}

impl Pressed {
    pub(super) fn place(
        self,
        step: Step,
    ) -> Option<TextPlace> {
        match step {
            Step::Letters => self.nearest,
            Step::Words => self.letter,
            Step::Lines => self.line,
        }
    }
}
