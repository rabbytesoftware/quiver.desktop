use indexmap::IndexMap;

use super::removal_under_way::RemovalUnderWay;
use crate::arrow_details::removal::Removal;
use crate::domain::ArrowEntry;

#[derive(Default)]
pub(super) struct RemovalsUnderWay {
    begun: u64,
    waiting: Vec<RemovalUnderWay>,
}

impl RemovalsUnderWay {
    pub fn holds(
        &self,
        arrow: &str,
    ) -> bool {
        self.waiting.iter().any(|removal| removal.arrow == arrow)
    }

    pub fn begin(
        &mut self,
        arrow: &str,
        removal: Removal,
        row: Option<&ArrowEntry>,
    ) -> Option<u64> {
        if self.holds(arrow) {
            return None;
        }
        self.begun += 1;
        let begun = RemovalUnderWay::new(self.begun, arrow, removal, row);
        self.waiting.push(begun);
        Some(self.begun)
    }

    pub fn end(
        &mut self,
        number: u64,
    ) {
        self.waiting.retain(|removal| removal.number != number);
    }

    pub fn accepted(
        &mut self,
        number: u64,
        rows: &IndexMap<String, ArrowEntry>,
    ) {
        self.waiting
            .retain(|removal| removal.number != number || rows.contains_key(&removal.arrow));
    }

    pub fn follow(
        &mut self,
        rows: &IndexMap<String, ArrowEntry>,
    ) {
        self.waiting
            .retain(|removal| !removal.is_told_by(rows.get(&removal.arrow)));
    }

    pub fn forget_all(&mut self) {
        self.waiting.clear();
    }
}
