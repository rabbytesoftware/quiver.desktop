use gpui::SharedString;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlertNotice {
    pub line: SharedString,
    pub agree: SharedString,
}
