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
    #[error("it is installed or being installed")]
    StillInstalled,
    #[error("Quiver is connected to another host now")]
    HostChanged,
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

    pub fn is_not_found(&self) -> bool {
        matches!(self, Error::Api(e) if e.is_not_found())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
