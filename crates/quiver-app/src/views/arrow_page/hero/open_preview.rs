use gpui::FocusHandle;

pub(in crate::views::arrow_page) struct OpenPreview {
    pub focus: FocusHandle,
    is_open: bool,
    was_open_at_press: bool,
}

impl OpenPreview {
    pub fn new(focus: FocusHandle) -> Self {
        Self {
            focus,
            is_open: false,
            was_open_at_press: false,
        }
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn press(&mut self) {
        self.was_open_at_press = self.is_open;
    }

    pub fn toggle(&mut self) {
        let was_open = std::mem::take(&mut self.was_open_at_press);
        self.is_open = !was_open && !self.is_open;
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    fn preview(cx: &mut TestAppContext) -> OpenPreview {
        OpenPreview::new(cx.update(|cx| cx.focus_handle()))
    }

    #[gpui::test]
    fn a_click_opens_it_and_the_next_one_closes_it(cx: &mut TestAppContext) {
        let mut preview = preview(cx);
        for expected in [true, false, true] {
            preview.toggle();
            assert_eq!(preview.is_open(), expected);
        }
    }

    #[gpui::test]
    fn a_press_that_already_closed_it_does_not_open_it_again(cx: &mut TestAppContext) {
        let mut preview = preview(cx);
        preview.toggle();
        preview.press();
        preview.close();
        preview.toggle();
        assert!(!preview.is_open());
        preview.press();
        preview.toggle();
        assert!(preview.is_open());
    }
}
