const MARKS: [&str; 2] = ["```", "~~~"];

#[derive(Default)]
pub(super) struct Fence(Option<&'static str>);

impl Fence {
    pub(super) fn holds(
        &mut self,
        line: &str,
    ) -> bool {
        let start = line.trim_start();
        let mark = MARKS.into_iter().find(|mark| start.starts_with(mark));
        match (self.0, mark) {
            (None, Some(_)) => self.0 = mark,
            (Some(open), Some(mark)) if open == mark => self.0 = None,
            (None, None) => return false,
            _ => {}
        }
        true
    }
}
