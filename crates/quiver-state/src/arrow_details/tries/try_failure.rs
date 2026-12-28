use crate::arrow_details::invoke::StartAnswer;
use crate::arrow_details::not_accepted::Refusal;
use crate::arrow_details::release_variables::ReleaseFailure;
use crate::arrow_details::variable_form::FieldError;
use crate::core_api::ApiError;
use crate::extensions::RemovalAnswer;
use crate::{Error, Result};

#[derive(Debug, Clone, PartialEq)]
pub enum TryFailure {
    Failed(Error),
    Refused(String),
    NotAccepted {
        refusal: Refusal,
        parent: Option<String>,
        message: String,
    },
    ExtensionStays {
        extensions: Vec<String>,
        message: String,
    },
    OtherPlatform(String),
    ParentMissing(String),
    FixValues(Vec<(String, FieldError)>),
    ReleaseFailed(ReleaseFailure),
}

impl TryFailure {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Failed(_) | Self::Refused(_) => "refused",
            Self::NotAccepted { .. } => "an extension doesn't fit",
            Self::ExtensionStays { .. } => "an extension stays",
            Self::OtherPlatform(_) => "not for this platform",
            Self::ParentMissing(_) => "its app isn't installed",
            Self::FixValues(_) => "values that don't fit",
            Self::ReleaseFailed(_) => "no release",
        }
    }

    fn refused_by_core(refused: &ApiError) -> Self {
        match Refusal::in_answer(refused) {
            Some(refusal) => Self::NotAccepted {
                refusal,
                parent: None,
                message: refused.message.clone(),
            },
            None => Self::Failed(Error::Api(refused.clone())),
        }
    }

    fn of_error(err: &Error) -> Option<Self> {
        match err {
            Error::Replaced { .. } => None,
            Error::Api(refused) => Some(Self::refused_by_core(refused)),
            err => Some(Self::Failed(err.clone())),
        }
    }

    pub fn of_start(answer: &Result<StartAnswer>) -> Option<Self> {
        match answer {
            Err(err) => Self::of_error(err),
            Ok(StartAnswer::NotAccepted {
                refusal,
                parent,
                message,
            }) => Some(Self::NotAccepted {
                refusal: refusal.clone(),
                parent: parent.clone(),
                message: message.clone(),
            }),
            Ok(StartAnswer::OtherPlatform(platform)) => Some(Self::OtherPlatform(platform.clone())),
            Ok(StartAnswer::FixValues(fields)) => Some(Self::FixValues(fields.clone())),
            Ok(StartAnswer::ReleaseFailed(failure)) => Some(Self::ReleaseFailed(failure.clone())),
            Ok(
                StartAnswer::Sent
                | StartAnswer::UnderWay
                | StartAnswer::UpToDate
                | StartAnswer::AskConsent(_)
                | StartAnswer::OpenParent(_),
            ) => None,
        }
    }

    pub fn of_removal(answer: &Result<RemovalAnswer>) -> Option<Self> {
        match answer {
            Err(err) => Self::of_error(err),
            Ok(RemovalAnswer::Refused(message)) => Some(Self::Refused(message.clone())),
            Ok(RemovalAnswer::ExtensionStays {
                extensions,
                message,
            }) => Some(Self::ExtensionStays {
                extensions: extensions.clone(),
                message: message.clone(),
            }),
            Ok(
                RemovalAnswer::Started
                | RemovalAnswer::UnderWay
                | RemovalAnswer::StillGoing
                | RemovalAnswer::Gone,
            ) => None,
        }
    }

    pub fn of_leaving(answer: &Result<()>) -> Option<Self> {
        answer.as_ref().err().and_then(Self::of_error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::Action;
    use crate::arrow_details::not_accepted::{Problem, Rule};
    use crate::arrow_details::release_variables::ReleaseResolveErrorKind;
    use crate::consent::ConsentQuestion;

    fn refused() -> Error {
        Error::Api(ApiError::new("a service cannot start", 422))
    }

    fn failed(error: Error) -> Option<TryFailure> {
        Some(TryFailure::Failed(error))
    }

    fn offline() -> ReleaseFailure {
        ReleaseFailure {
            kind: ReleaseResolveErrorKind::Offline,
            detail: "no connection".into(),
        }
    }

    #[test]
    fn a_start_failed_when_core_or_a_check_before_it_refused() {
        let question = ConsentQuestion {
            arrow: "Game".into(),
            action: Action::Start,
            groups: vec![],
            permissions: vec![],
        };
        let fields = vec![("PORT".to_string(), FieldError::NotANumber)];
        let arrow = || "game@stable".to_string();
        let silent = Error::KeychainSilent { namespace: arrow() };
        for (answer, expected) in [
            (Err(refused()), failed(refused())),
            (Err(Error::HostChanged), failed(Error::HostChanged)),
            (Err(Error::Replaced { namespace: arrow() }), None),
            (Err(silent.clone()), failed(silent)),
            (
                Ok(StartAnswer::OtherPlatform("linux/arm64".into())),
                Some(TryFailure::OtherPlatform("linux/arm64".into())),
            ),
            (
                Ok(StartAnswer::FixValues(fields.clone())),
                Some(TryFailure::FixValues(fields)),
            ),
            (
                Ok(StartAnswer::ReleaseFailed(offline())),
                Some(TryFailure::ReleaseFailed(offline())),
            ),
            (Ok(StartAnswer::Sent), None),
            (Ok(StartAnswer::UnderWay), None),
            (Ok(StartAnswer::UpToDate), None),
            (Ok(StartAnswer::AskConsent(question)), None),
            (Ok(StartAnswer::OpenParent("app".into())), None),
        ] {
            assert_eq!(TryFailure::of_start(&answer), expected, "{answer:?}");
        }
    }

    #[test]
    fn giving_up_waiting_for_an_uninstall_is_no_failure() {
        let stays = RemovalAnswer::ExtensionStays {
            extensions: vec!["Linear".into()],
            message: "a service cannot start".into(),
        };
        let named = Some(TryFailure::ExtensionStays {
            extensions: vec!["Linear".into()],
            message: "a service cannot start".into(),
        });
        for (answer, expected) in [
            (Err(refused()), failed(refused())),
            (Err(Error::HostChanged), failed(Error::HostChanged)),
            (Ok(stays), named),
            (
                Ok(RemovalAnswer::Refused("a service cannot start".into())),
                Some(TryFailure::Refused("a service cannot start".into())),
            ),
            (Ok(RemovalAnswer::Started), None),
            (Ok(RemovalAnswer::UnderWay), None),
            (Ok(RemovalAnswer::StillGoing), None),
            (Ok(RemovalAnswer::Gone), None),
        ] {
            assert_eq!(TryFailure::of_removal(&answer), expected, "{answer:?}");
        }
    }

    #[test]
    fn the_kind_of_a_failure_quotes_nothing() {
        const SECRET: &str = "hunter2";
        let said = || SECRET.to_string();
        let failures = [
            TryFailure::Failed(Error::Backend(said())),
            TryFailure::Refused(said()),
            TryFailure::ParentMissing(said()),
            TryFailure::ExtensionStays {
                extensions: vec![said()],
                message: said(),
            },
            TryFailure::NotAccepted {
                refusal: Refusal {
                    extensions: vec![said()],
                    problems: vec![Problem {
                        rule: Rule::StepNotAllowed,
                        method: Some(said()),
                        text: Some(said()),
                    }],
                },
                parent: Some(said()),
                message: said(),
            },
            TryFailure::OtherPlatform(said()),
            TryFailure::FixValues(vec![(said(), FieldError::NotANumber)]),
            TryFailure::ReleaseFailed(ReleaseFailure {
                kind: ReleaseResolveErrorKind::Offline,
                detail: said(),
            }),
        ];
        let kinds = failures.map(|failure| failure.kind());
        let expected = [
            "refused",
            "refused",
            "its app isn't installed",
            "an extension stays",
            "an extension doesn't fit",
            "not for this platform",
            "values that don't fit",
            "no release",
        ];
        assert_eq!(kinds, expected);
    }

    #[test]
    fn leaving_the_library_fails_only_with_an_error() {
        for (answer, expected) in [
            (Ok(()), None),
            (Err(refused()), failed(refused())),
            (Err(Error::HostChanged), failed(Error::HostChanged)),
        ] {
            assert_eq!(TryFailure::of_leaving(&answer), expected, "{answer:?}");
        }
    }
}
