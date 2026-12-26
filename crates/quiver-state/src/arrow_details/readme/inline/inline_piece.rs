use super::InlineStyle;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlinePiece {
    pub text: String,
    pub style: InlineStyle,
}
