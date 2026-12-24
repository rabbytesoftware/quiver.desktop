use quiver_platform::Question;
use quiver_ui::{AlertRequest, AlertRole};

pub(super) fn question_of(request: &AlertRequest) -> Question {
    Question {
        title: request.title.to_string(),
        message: request.message.to_string(),
        cancel: request.cancel.to_string(),
        go: request.go.to_string(),
        is_destructive: request.role == AlertRole::Destructive,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn something_is_lost_only_when_the_question_says_so() {
        for (role, is_destructive) in [(AlertRole::Accept, false), (AlertRole::Destructive, true)] {
            let asked = question_of(&AlertRequest {
                title: "Remove Lab?".into(),
                message: "It is gone.".into(),
                cancel: "Cancel".into(),
                go: "Remove".into(),
                role,
            });
            let wanted = Question {
                title: "Remove Lab?".to_owned(),
                message: "It is gone.".to_owned(),
                cancel: "Cancel".to_owned(),
                go: "Remove".to_owned(),
                is_destructive,
            };
            assert_eq!(asked, wanted);
        }
    }
}
