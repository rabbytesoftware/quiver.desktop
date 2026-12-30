use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Seen {
    rows: Option<BTreeSet<String>>,
    came: BTreeSet<String>,
}

impl Seen {
    pub(super) fn see(
        &mut self,
        rows: BTreeSet<String>,
    ) {
        if let Some(known) = &self.rows {
            self.came.extend(&rows - known);
        }
        self.rows = Some(rows);
    }

    pub(super) fn without(
        &mut self,
        row: &str,
    ) {
        self.came.remove(row);
        if let Some(rows) = &mut self.rows {
            rows.remove(row);
        }
    }

    pub(super) fn rows(&self) -> BTreeSet<String> {
        self.rows.clone().unwrap_or_default()
    }

    pub(super) fn came(&self) -> &BTreeSet<String> {
        &self.came
    }
}
