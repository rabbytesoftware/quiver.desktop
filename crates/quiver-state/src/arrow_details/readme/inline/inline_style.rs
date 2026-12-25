#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InlineStyle {
    pub is_bold: bool,
    pub is_italic: bool,
    pub is_struck: bool,
    pub is_code: bool,
    pub link: Option<String>,
}
