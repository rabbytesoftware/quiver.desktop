use crate::arrow_details::release_variables::ReleaseFailure;
use crate::arrow_details::variable_form::FieldError;
use crate::consent::ConsentQuestion;

#[derive(Debug, Clone, PartialEq)]
pub enum StartAnswer {
    Sent,
    UnderWay,
    UpToDate,
    AskConsent(ConsentQuestion),
    OtherPlatform(String),
    OpenParent(String),
    FixValues(Vec<(String, FieldError)>),
    ReleaseFailed(ReleaseFailure),
}
