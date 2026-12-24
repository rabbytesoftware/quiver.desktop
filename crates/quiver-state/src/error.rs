use crate::arrow_details::variable_form::FieldError;
use crate::core_api::ApiError;

const MISSING: &str = "missing field";
const UNEXPECTED_SHAPE: &str = "its shape is unexpected";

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
        let said = err.to_string();
        let message = match said.starts_with(MISSING) {
            true => said,
            false => UNEXPECTED_SHAPE.into(),
        };
        Error::Decode { what, message }
    }

    pub fn is_not_found(&self) -> bool {
        matches!(self, Error::Api(e) if e.is_not_found())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;

    #[derive(Debug, Deserialize)]
    struct Printed {
        #[serde(rename = "output")]
        _output: u32,
    }

    #[test]
    fn an_answer_that_cannot_be_decoded_is_never_quoted() {
        for (answer, said) in [
            (json!({"output": "hunter2"}), UNEXPECTED_SHAPE),
            (json!("hunter2"), UNEXPECTED_SHAPE),
            (json!({}), "missing field `output`"),
        ] {
            let err = serde_json::from_value::<Printed>(answer).unwrap_err();
            let expected = format!("could not decode a run: {said}");
            assert_eq!(Error::decode("a run", err).to_string(), expected);
        }
    }
}
