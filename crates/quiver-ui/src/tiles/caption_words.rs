use gpui::SharedString;

#[derive(Default)]
pub(crate) struct CaptionWords {
    pub heading: Option<SharedString>,
    pub text: SharedString,
    pub is_whole_in_a_tooltip: bool,
}
