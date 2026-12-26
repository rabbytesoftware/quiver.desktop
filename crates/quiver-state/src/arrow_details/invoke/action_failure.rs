use crate::Error;

const NO_ANSWER: u16 = 0;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ActionFailure {
    pub status: Option<u16>,
    pub message: String,
}

impl From<&Error> for ActionFailure {
    fn from(error: &Error) -> Self {
        match error {
            Error::Api(api) => Self {
                status: Some(api.status).filter(|status| *status != NO_ANSWER),
                message: api.message.clone(),
            },
            other => Self {
                status: None,
                message: other.to_string(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core_api::ApiError;

    #[test]
    fn it_keeps_the_status_core_answered_with() {
        let failure = |status, message: &str| ActionFailure {
            status,
            message: message.into(),
        };
        for (error, wanted) in [
            (
                Error::Api(ApiError::new("full", 422)),
                failure(Some(422), "full"),
            ),
            (Error::Api(ApiError::new("away", 0)), failure(None, "away")),
            (
                Error::HostChanged,
                failure(None, "Quiver is connected to another host now"),
            ),
        ] {
            assert_eq!(ActionFailure::from(&error), wanted);
        }
    }
}
