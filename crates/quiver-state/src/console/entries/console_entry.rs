use super::NewEntry;

#[derive(Clone, PartialEq, Debug)]
pub struct ConsoleEntry {
    pub id: u64,
    pub body: NewEntry,
}
