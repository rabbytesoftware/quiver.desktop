use std::collections::HashSet;

use gtk::ResponseType;

#[derive(Debug, Default)]
pub(super) struct AnswerOnRelease {
    keys_down: HashSet<u16>,
    waiting: Option<ResponseType>,
}

impl AnswerOnRelease {
    pub fn key_goes_down(
        &mut self,
        key: u16,
    ) {
        self.keys_down.insert(key);
    }

    pub fn key_is_let_go(
        &mut self,
        key: u16,
    ) -> Option<ResponseType> {
        self.keys_down.remove(&key);
        if !self.keys_down.is_empty() {
            return None;
        }
        self.waiting.take()
    }

    pub fn keyboard_is_gone(&mut self) -> Option<ResponseType> {
        self.keys_down.clear();
        self.waiting.take()
    }

    pub fn answered(
        &mut self,
        response: ResponseType,
    ) -> Option<ResponseType> {
        if !self.keys_down.is_empty() && response != ResponseType::None {
            self.waiting.get_or_insert(response);
            return None;
        }
        Some(response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENTER: u16 = 36;
    const SHIFT: u16 = 50;

    #[test]
    fn an_answer_by_key_counts_when_every_key_is_let_go() {
        let mut answer = AnswerOnRelease::default();
        answer.key_goes_down(ENTER);
        answer.key_goes_down(ENTER);
        assert_eq!(answer.answered(ResponseType::Accept), None);
        assert_eq!(answer.answered(ResponseType::Cancel), None);
        answer.key_goes_down(SHIFT);
        assert_eq!(answer.key_is_let_go(SHIFT), None);
        assert_eq!(answer.key_is_let_go(ENTER), Some(ResponseType::Accept));
        assert_eq!(answer.key_is_let_go(ENTER), None);
    }

    #[test]
    fn a_click_a_tap_and_an_alert_that_is_let_go_wait_for_no_key() {
        let mut answer = AnswerOnRelease::default();
        let accept = ResponseType::Accept;
        assert_eq!(answer.answered(accept), Some(accept));
        answer.key_goes_down(ENTER);
        assert_eq!(answer.key_is_let_go(ENTER), None);
        assert_eq!(answer.answered(accept), Some(accept));
        answer.key_goes_down(ENTER);
        let let_go = ResponseType::None;
        assert_eq!(answer.answered(let_go), Some(let_go));
    }

    #[test]
    fn a_dialog_that_loses_the_keyboard_waits_for_no_key_either() {
        let mut answer = AnswerOnRelease::default();
        answer.key_goes_down(ENTER);
        answer.key_goes_down(SHIFT);
        assert_eq!(answer.answered(ResponseType::Accept), None);
        assert_eq!(answer.keyboard_is_gone(), Some(ResponseType::Accept));
        let cancel = ResponseType::Cancel;
        assert_eq!(answer.answered(cancel), Some(cancel));
    }
}
