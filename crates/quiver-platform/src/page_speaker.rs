use crate::DialogWords;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageSpeaker {
    pub name: String,
    pub words: DialogWords,
}
