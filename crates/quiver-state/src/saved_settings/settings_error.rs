use crate::arrow_details::variable_form::FieldError;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum SettingsError {
    #[error("{}", .0.message())]
    Invalid(FieldError),
    #[error("{0}")]
    File(String),
    #[error("{variable}: {message}")]
    Keychain { variable: String, message: String },
}
