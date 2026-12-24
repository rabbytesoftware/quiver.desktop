use gtk::ResponseType;

#[derive(Debug, Default)]
pub(super) struct AnswerOnRelease {
    is_key_down: bool,
    waiting: Option<ResponseType>,
}

impl AnswerOnRelease {
    pub fn key_goes_down(&mut self) {
        self.is_key_down = true;
    }

    pub fn key_is_let_go(&mut self) -> Option<ResponseType> {
        self.is_key_down = false;
        self.waiting.take()
    }

    pub fn answered(
        &mut self,
        response: ResponseType,
    ) -> Option<ResponseType> {
        if self.is_key_down && response != ResponseType::None {
            self.waiting.get_or_insert(response);
            return None;
        }
        Some(response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_by_key_counts_when_the_key_is_let_go() {
        let mut answer = AnswerOnRelease::default();
        answer.key_goes_down();
        answer.key_goes_down();
        assert_eq!(answer.answered(ResponseType::Accept), None);
        assert_eq!(answer.answered(ResponseType::Cancel), None);
        assert_eq!(answer.key_is_let_go(), Some(ResponseType::Accept));
        assert_eq!(answer.key_is_let_go(), None);
    }

    #[test]
    fn a_click_a_tap_and_an_alert_that_is_let_go_wait_for_no_key() {
        let mut answer = AnswerOnRelease::default();
        let accept = ResponseType::Accept;
        assert_eq!(answer.answered(accept), Some(accept));
        answer.key_goes_down();
        assert_eq!(answer.key_is_let_go(), None);
        assert_eq!(answer.answered(accept), Some(accept));
        answer.key_goes_down();
        let let_go = ResponseType::None;
        assert_eq!(answer.answered(let_go), Some(let_go));
    }
}
