use crate::arrow_details::variable_form::FieldError;
use crate::core_api::ApiError;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Api(#[from] ApiError),
    #[error("could not decode {what}: {message}")]
    Decode { what: &'static str, message: String },
    #[error("backend: {0}")]
    Backend(String),
    #[error("{0}")]
    Unreachable(String),
    #[error("the pairing code was not accepted")]
    PairingRefused,
    #[error("the certificate isn't valid")]
    Certificate { host: String },
    #[error("the Core redirects to https, where none answers")]
    OnlyOverHttps { host: String },
    #[error("{}", .0.message())]
    InvalidValue(FieldError),
    #[error("{0}")]
    SettingsFile(String),
    #[error("{variable}: {message}")]
    Keychain { variable: String, message: String },
    #[error("the keychain did not answer for {namespace}")]
    KeychainSilent { namespace: String },
    #[error("another action on {namespace} came after this one")]
    Replaced { namespace: String },
    #[error("{}", .reason.clone().unwrap_or_else(|| format!("{namespace} did not stop")))]
    NotStopped {
        namespace: String,
        reason: Option<String>,
    },
    #[error("{namespace} could not be installed")]
    NeedNotInstalled {
        namespace: String,
        reason: Option<String>,
    },
    #[error("it is installed or being installed")]
    StillInstalled,
    #[error("Quiver is connected to another host now")]
    HostChanged,
    #[error("Quiver Core on this host is too old")]
    OldCore,
    #[error("another switch came after this one")]
    Superseded,
    #[error("the host was removed")]
    HostRemoved,
    #[error("the arrow was removed or switched to another version")]
    ArrowGone,
}

impl Error {
    pub(crate) fn decode(
        what: &'static str,
        err: serde_json::Error,
    ) -> Self {
        Error::Decode {
            what,
            message: err.to_string(),
        }
    }

    pub fn without_what_core_said(&self) -> String {
        match self {
            Self::Api(answer) => answer.without_what_core_said(),
            Self::Decode { what, .. } => format!("could not decode {what}"),
            Self::NotStopped { namespace, .. } => format!("{namespace} did not stop"),
            told_by_quiver => told_by_quiver.to_string(),
        }
    }

    pub fn is_answered(&self) -> bool {
        matches!(self, Error::Api(answer) if !answer.is_unanswered)
    }

    pub fn is_not_found(&self) -> bool {
        matches!(self, Error::Api(e) if e.is_not_found())
    }

    pub fn is_not_ready(&self) -> bool {
        matches!(self, Error::Api(e) if e.is_not_ready())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_of_the_log_repeats_nothing_core_said() {
        for (error, line) in [
            (
                Error::Api(ApiError::new("hunter2", 422)),
                "quiver.core answered 422",
            ),
            (Error::Api(ApiError::transport("refused")), "refused"),
            (
                Error::Api(ApiError::unanswered("no socket", 502)),
                "no socket",
            ),
            (
                Error::Decode {
                    what: "arrow",
                    message: "hunter2".into(),
                },
                "could not decode arrow",
            ),
            (
                Error::NotStopped {
                    namespace: "game@stable".into(),
                    reason: Some("hunter2".into()),
                },
                "game@stable did not stop",
            ),
            (Error::Superseded, "another switch came after this one"),
        ] {
            assert_eq!(error.without_what_core_said(), line);
        }
    }
}
