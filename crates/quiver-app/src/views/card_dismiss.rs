use gpui::FocusHandle;

pub struct CardDismiss<K> {
    pub focus: FocusHandle,
    open_at_press: Option<K>,
}

impl<K: Copy + PartialEq> CardDismiss<K> {
    pub fn new(focus: FocusHandle) -> Self {
        Self {
            focus,
            open_at_press: None,
        }
    }

    pub fn press(
        &mut self,
        open: Option<K>,
    ) {
        self.open_at_press = open;
    }

    pub fn next(
        &mut self,
        card: K,
        open: Option<K>,
    ) -> Option<K> {
        let at_press = self.open_at_press.take();
        if at_press == Some(card) {
            return None;
        }
        if open == Some(card) {
            None
        } else {
            Some(card)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Card {
        Steps,
        Info,
    }

    fn dismiss(cx: &mut gpui::TestAppContext) -> CardDismiss<Card> {
        CardDismiss::new(cx.update(|cx| cx.focus_handle()))
    }

    #[gpui::test]
    fn a_click_on_the_trigger_of_a_closed_card_opens_it(cx: &mut gpui::TestAppContext) {
        let mut d = dismiss(cx);
        d.press(None);
        assert_eq!(d.next(Card::Steps, None), Some(Card::Steps));
    }

    #[gpui::test]
    fn pressing_the_trigger_of_an_open_card_closes_it_and_the_click_does_not_reopen(
        cx: &mut gpui::TestAppContext
    ) {
        let mut d = dismiss(cx);
        d.press(Some(Card::Steps));
        assert_eq!(d.next(Card::Steps, None), None);
    }

    #[gpui::test]
    fn the_other_trigger_opens_its_own_card_while_one_is_up(cx: &mut gpui::TestAppContext) {
        let mut d = dismiss(cx);
        d.press(Some(Card::Steps));
        assert_eq!(d.next(Card::Info, None), Some(Card::Info));
    }

    #[gpui::test]
    fn a_keyboard_click_toggles_on_the_current_state(cx: &mut gpui::TestAppContext) {
        let mut d = dismiss(cx);
        assert_eq!(d.next(Card::Info, Some(Card::Info)), None);
        assert_eq!(d.next(Card::Info, None), Some(Card::Info));
    }

    #[gpui::test]
    fn a_press_decides_one_click_only(cx: &mut gpui::TestAppContext) {
        let mut d = dismiss(cx);
        d.press(Some(Card::Steps));
        assert_eq!(d.next(Card::Steps, None), None);
        assert_eq!(d.next(Card::Steps, None), Some(Card::Steps));
    }
}
