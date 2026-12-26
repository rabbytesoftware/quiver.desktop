use super::TryFailure;
use crate::arrow_details::invoke::StartAnswer;
use crate::extensions::RemovalAnswer;
use crate::Result;

#[derive(Debug, Clone, PartialEq)]
pub enum TryEnd {
    Taken,
    NotTaken,
    Failed(TryFailure),
}

impl TryEnd {
    fn told_by(
        failure: Option<TryFailure>,
        is_taken: bool,
    ) -> Self {
        match failure {
            Some(failure) => Self::Failed(failure),
            None if is_taken => Self::Taken,
            None => Self::NotTaken,
        }
    }

    pub fn of_start(answer: &Result<StartAnswer>) -> Self {
        let is_taken = matches!(
            answer,
            Ok(StartAnswer::Sent | StartAnswer::UnderWay | StartAnswer::UpToDate)
        );
        Self::told_by(TryFailure::of_start(answer), is_taken)
    }

    pub fn of_removal(answer: &Result<RemovalAnswer>) -> Self {
        Self::told_by(TryFailure::of_removal(answer), answer.is_ok())
    }

    pub fn of_leaving(answer: &Result<()>) -> Self {
        Self::told_by(TryFailure::of_leaving(answer), answer.is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::Action;
    use crate::consent::ConsentQuestion;
    use crate::core_api::ApiError;
    use crate::Error;

    fn refused() -> Error {
        Error::Api(ApiError::new("no", 422))
    }

    fn failed() -> TryEnd {
        TryEnd::Failed(TryFailure::Refused("no".into()))
    }

    #[test]
    fn a_start_is_taken_when_core_has_it_or_has_nothing_left_to_do() {
        let question = ConsentQuestion {
            arrow: "Game".into(),
            action: Action::Start,
            groups: vec![],
            permissions: vec![],
        };
        let namespace = "game@stable".to_string();
        for (answer, expected) in [
            (Ok(StartAnswer::Sent), TryEnd::Taken),
            (Ok(StartAnswer::UnderWay), TryEnd::Taken),
            (Ok(StartAnswer::UpToDate), TryEnd::Taken),
            (Ok(StartAnswer::AskConsent(question)), TryEnd::NotTaken),
            (Ok(StartAnswer::OpenParent("app".into())), TryEnd::NotTaken),
            (Err(Error::HostChanged), TryEnd::NotTaken),
            (Err(Error::Replaced { namespace }), TryEnd::NotTaken),
            (Err(refused()), failed()),
        ] {
            assert_eq!(TryEnd::of_start(&answer), expected, "{answer:?}");
        }
    }

    #[test]
    fn a_removal_is_taken_unless_it_failed_or_the_host_changed() {
        for (answer, expected) in [
            (Ok(RemovalAnswer::Started), TryEnd::Taken),
            (Ok(RemovalAnswer::Gone), TryEnd::Taken),
            (Ok(RemovalAnswer::Refused("no".into())), failed()),
            (Err(Error::HostChanged), TryEnd::NotTaken),
            (Err(refused()), failed()),
        ] {
            assert_eq!(TryEnd::of_removal(&answer), expected, "{answer:?}");
        }
        for (answer, expected) in [
            (Ok(()), TryEnd::Taken),
            (Err(Error::HostChanged), TryEnd::NotTaken),
            (
                Err(Error::StillInstalled),
                TryEnd::Failed(TryFailure::Refused(Error::StillInstalled.to_string())),
            ),
            (Err(refused()), failed()),
        ] {
            assert_eq!(TryEnd::of_leaving(&answer), expected, "{answer:?}");
        }
    }
}
