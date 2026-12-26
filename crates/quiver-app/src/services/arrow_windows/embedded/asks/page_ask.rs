#[cfg(any(test, not(target_os = "macos")))]
use gpui::AnyWindowHandle;

#[derive(Clone, PartialEq, Eq)]
pub(in super::super) enum PageAsk {
    OpenLink(String),
    #[cfg(any(test, not(target_os = "macos")))]
    Press(AnyWindowHandle, &'static str),
}
