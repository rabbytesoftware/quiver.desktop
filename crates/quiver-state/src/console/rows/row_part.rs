use super::PartTone;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowPart {
    pub text: String,
    pub tone: PartTone,
}

impl RowPart {
    pub(super) fn new(
        text: impl Into<String>,
        tone: PartTone,
    ) -> Self {
        Self {
            text: text.into(),
            tone,
        }
    }
}
