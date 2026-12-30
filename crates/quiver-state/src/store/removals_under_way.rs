use std::collections::BTreeMap;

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
        reads_begun: u64,
        rows: &IndexMap<String, ArrowEntry>,
    ) {
        self.waiting
            .retain(|removal| removal.number != number || rows.contains_key(&removal.arrow));
        let mut waiting = self.waiting.iter_mut();
        if let Some(removal) = waiting.find(|removal| removal.number == number) {
            removal.accepted_after_read = Some(reads_begun);
        }
    }

    pub fn read_ended(
        &mut self,
        read: u64,
    ) {
        self.waiting.retain(|removal| !removal.ends_with_read(read));
    }

    pub fn note_frame(
        &mut self,
        arrow: &str,
    ) {
        let mut waiting = self.waiting.iter_mut();
        if let Some(removal) = waiting.find(|removal| removal.arrow == arrow) {
            removal.has_moved = true;
        }
    }

    pub fn waits_for_a_frame(
        &self,
        arrow: &str,
    ) -> bool {
        let mut waiting = self.waiting.iter();
        waiting.any(|removal| removal.arrow == arrow && !removal.has_moved)
    }

    pub fn by_arrow(&self) -> BTreeMap<String, Removal> {
        let waiting = self.waiting.iter();
        waiting
            .map(|removal| (removal.arrow.clone(), removal.removal))
            .collect()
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

#[cfg(test)]
mod tests;
