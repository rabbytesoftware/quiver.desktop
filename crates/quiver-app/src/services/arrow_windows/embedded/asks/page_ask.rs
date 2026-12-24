use gpui::AnyWindowHandle;

#[derive(Clone, PartialEq, Eq)]
pub(in super::super) enum PageAsk {
    OpenLink(String),
    Press(AnyWindowHandle, &'static str),
}
