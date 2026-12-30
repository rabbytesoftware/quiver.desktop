#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub title: String,
    pub message: String,
    pub cancel: String,
    pub go: String,
    pub is_destructive: bool,
}

impl Question {
    pub fn goes_ahead_on_return(&self) -> bool {
        !self.is_destructive
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn return_goes_ahead_only_when_nothing_is_lost() {
        for (is_destructive, goes_ahead) in [(true, false), (false, true)] {
            let question = Question {
                title: "Remove Lab?".into(),
                message: "It is gone.".into(),
                cancel: "Cancel".into(),
                go: "Remove".into(),
                is_destructive,
            };
            assert_eq!(question.goes_ahead_on_return(), goes_ahead);
        }
    }
}
