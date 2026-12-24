use gtk::ResponseType;

#[derive(Debug, Default)]
pub(super) struct AnswerOnRelease {
    key: Option<u16>,
    waiting: Option<ResponseType>,
}

impl AnswerOnRelease {
    pub fn answering_key_goes_down(
        &mut self,
        key: u16,
    ) {
        if self.waiting.is_none() {
            self.key = Some(key);
        }
    }

    pub fn key_is_let_go(
        &mut self,
        key: u16,
    ) -> Option<ResponseType> {
        if self.key != Some(key) {
            return None;
        }
        self.keyboard_is_gone()
    }

    pub fn keyboard_is_gone(&mut self) -> Option<ResponseType> {
        self.key = None;
        self.waiting.take()
    }

    pub fn answered_by_key(
        &mut self,
        response: ResponseType,
    ) -> Option<ResponseType> {
        if self.key.is_none() || response == ResponseType::None {
            return Some(response);
        }
        self.waiting.get_or_insert(response);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENTER: u16 = 36;
    const SPACE: u16 = 65;
    const ACCEPT: ResponseType = ResponseType::Accept;

    #[test]
    fn an_answer_by_key_counts_when_that_key_is_let_go() {
        let mut answer = AnswerOnRelease::default();
        answer.answering_key_goes_down(ENTER);
        assert_eq!(answer.answered_by_key(ACCEPT), None);
        assert_eq!(answer.answered_by_key(ResponseType::Cancel), None);
        answer.answering_key_goes_down(SPACE);
        assert_eq!(answer.key_is_let_go(SPACE), None);
        assert_eq!(answer.key_is_let_go(ENTER), Some(ACCEPT));
        assert_eq!(answer.key_is_let_go(ENTER), None);
    }

    #[test]
    fn without_such_a_key_nothing_waits() {
        let mut answer = AnswerOnRelease::default();
        assert_eq!(answer.answered_by_key(ACCEPT), Some(ACCEPT));
        answer.answering_key_goes_down(ENTER);
        assert_eq!(answer.key_is_let_go(ENTER), None);
        assert_eq!(answer.answered_by_key(ACCEPT), Some(ACCEPT));
        answer.answering_key_goes_down(ENTER);
        let let_go = ResponseType::None;
        assert_eq!(answer.answered_by_key(let_go), Some(let_go));
    }

    #[test]
    fn a_dialog_that_loses_the_keyboard_waits_for_no_key_either() {
        let mut answer = AnswerOnRelease::default();
        answer.answering_key_goes_down(ENTER);
        assert_eq!(answer.answered_by_key(ACCEPT), None);
        assert_eq!(answer.keyboard_is_gone(), Some(ACCEPT));
        assert_eq!(answer.answered_by_key(ACCEPT), Some(ACCEPT));
    }
}
