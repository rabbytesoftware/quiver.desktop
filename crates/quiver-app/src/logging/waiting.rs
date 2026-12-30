use super::batch::Batch;

#[derive(Default)]
pub(super) struct Waiting {
    pub batch: Batch,
    pub being_written: bool,
}

impl Waiting {
    pub fn is_settled(&self) -> bool {
        self.batch.lines.is_empty() && !self.being_written
    }
}
