use std::collections::BTreeMap;

use super::Marks;
use crate::namespace::bare_namespace;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarksBook {
    marks: BTreeMap<String, Marks>,
}

impl MarksBook {
    pub fn record(
        &mut self,
        namespace: &str,
        marks: Marks,
    ) {
        self.marks
            .insert(bare_namespace(namespace).to_owned(), marks);
    }

    pub fn merge(
        &mut self,
        newer: &Self,
    ) {
        self.marks.extend(newer.marks.clone());
    }

    pub fn of(
        &self,
        namespace: &str,
    ) -> Option<&Marks> {
        self.marks.get(bare_namespace(namespace))
    }
}
