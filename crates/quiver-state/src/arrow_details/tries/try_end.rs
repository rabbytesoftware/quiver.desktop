use super::TryFailure;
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
    use crate::core_api::ApiError;
    use crate::Error;

    fn refused() -> Error {
        Error::Api(ApiError::new("no", 422))
    }

    fn failed(error: Error) -> TryEnd {
        TryEnd::Failed(TryFailure::Failed(error))
    }

    fn said() -> TryEnd {
        TryEnd::Failed(TryFailure::Refused("no".into()))
    }

    #[test]
    fn a_removal_is_taken_unless_it_failed() {
        for (answer, expected) in [
            (Ok(RemovalAnswer::Started), TryEnd::Taken),
            (Ok(RemovalAnswer::Gone), TryEnd::Taken),
            (Ok(RemovalAnswer::Refused("no".into())), said()),
            (Err(Error::HostChanged), failed(Error::HostChanged)),
            (Err(refused()), failed(refused())),
        ] {
            assert_eq!(TryEnd::of_removal(&answer), expected, "{answer:?}");
        }
        for (answer, expected) in [
            (Ok(()), TryEnd::Taken),
            (Err(Error::HostChanged), failed(Error::HostChanged)),
            (Err(Error::StillInstalled), failed(Error::StillInstalled)),
            (Err(refused()), failed(refused())),
        ] {
            assert_eq!(TryEnd::of_leaving(&answer), expected, "{answer:?}");
        }
    }
}
