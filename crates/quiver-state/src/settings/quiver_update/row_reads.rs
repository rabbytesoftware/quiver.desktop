mod read_row;

use crate::domain::LastReturn;

pub use read_row::ReadRow;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RowReads {
    newest: u64,
    row: Option<ReadRow>,
    has_failed: bool,
    over: Vec<LastReturn>,
}

impl RowReads {
    pub fn begin(&mut self) -> u64 {
        self.newest += 1;
        self.newest
    }

    pub fn is_newest(
        &self,
        number: u64,
    ) -> bool {
        self.newest == number
    }

    pub fn row(&self) -> Option<&ReadRow> {
        self.row.as_ref()
    }

    pub fn has_failed(&self) -> bool {
        self.has_failed
    }

    pub fn answered(
        &mut self,
        row: Option<ReadRow>,
    ) {
        self.has_failed = row.is_none();
        let Some(row) = row else {
            return;
        };
        self.end_run_before_a_move(&row);
        self.row = Some(row);
    }

    pub fn after(
        self,
        other: &Self,
    ) -> Self {
        Self {
            newest: self.newest.max(other.newest),
            ..self
        }
    }

    pub fn end(
        &mut self,
        run: &LastReturn,
    ) {
        if !self.is_over(run) {
            self.over.push(run.clone());
        }
    }

    pub fn end_last_run(&mut self) {
        let run = self.row.as_ref().and_then(|row| row.last_run.clone());
        if let Some(run) = run {
            self.end(&run);
        }
    }

    pub fn is_over(
        &self,
        run: &LastReturn,
    ) -> bool {
        let is_same = |over: &LastReturn| {
            let has_its_id = run.execution_id.is_some() && over.execution_id == run.execution_id;
            has_its_id || over == run
        };
        self.over.iter().any(is_same)
    }

    fn end_run_before_a_move(
        &mut self,
        row: &ReadRow,
    ) {
        let before = self.row.as_ref();
        let left = before.filter(|before| row.has_moved_from(&before.commit));
        if let Some(run) = left.and_then(|before| before.last_run.clone()) {
            self.end(&run);
        }
    }
}
