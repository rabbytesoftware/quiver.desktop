use super::Frame;

#[derive(Debug, Clone, PartialEq)]
pub struct Screen {
    pub name: String,
    pub frame: Frame,
}
