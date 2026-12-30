use gpui::SharedString;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlertNotice {
    pub title: SharedString,
    pub message: Option<SharedString>,
    pub agree: SharedString,
}
