use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeardRow {
    pub ranks: BTreeMap<String, u64>,
    pub last_begun: u64,
}

impl HeardRow {
    pub fn newest(&self) -> Option<&str> {
        let newest = self.ranks.iter().max_by_key(|(_, rank)| **rank);
        newest.map(|(id, _)| id.as_str())
    }
}
