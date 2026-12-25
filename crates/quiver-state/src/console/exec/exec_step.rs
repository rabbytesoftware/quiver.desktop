use crate::console::entries::NewEntry;

#[derive(Debug, Default, PartialEq)]
pub struct ExecStep {
    pub entries: Vec<NewEntry>,
    pub ended: bool,
}
