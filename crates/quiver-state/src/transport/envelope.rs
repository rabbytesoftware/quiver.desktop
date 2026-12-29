use serde::Deserialize;
use serde_json::{json, Value};

use crate::core_api::ApiError;

#[derive(Deserialize)]
pub(super) struct Envelope {
    #[serde(default)]
    pub(super) success: bool,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    detail: Option<Value>,
    #[serde(default)]
    data: Option<Value>,
    #[serde(default)]
    namespace: Option<String>,
}

impl Envelope {
    pub(super) fn parse(body: &str) -> Option<Self> {
        serde_json::from_str::<Option<Self>>(body).ok().flatten()
    }

    pub(super) fn into_answer(self) -> Option<Value> {
        let named = self.namespace.map(|row| json!({ "namespace": row }));
        self.data.or(named)
    }
}

pub(super) fn refusal(
    envelope: Option<Envelope>,
    status: u16,
    status_line: String,
) -> ApiError {
    let Some(envelope) = envelope else {
        return ApiError::new(status_line, status);
    };
    ApiError {
        code: envelope.code.filter(|code| !code.is_empty()),
        detail: envelope.detail.map(Box::new),
        namespace: envelope.namespace,
        ..ApiError::new(envelope.error.unwrap_or(status_line), status)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn error(body: &str) -> ApiError {
        refusal(
            Envelope::parse(body),
            422,
            "422 Unprocessable Entity".into(),
        )
    }

    #[test]
    fn a_failure_keeps_its_code_and_what_it_is_about() {
        let err = error(
            r#"{"success":false,"error":"needed","code":"dependents_exist","detail":{"namespaces":["a@1"]},"namespace":"b@1"}"#,
        );
        assert_eq!((err.status, err.message.as_str()), (422, "needed"));
        assert_eq!(err.code.as_deref(), Some("dependents_exist"));
        assert_eq!(err.detail.as_deref(), Some(&json!({"namespaces": ["a@1"]})));
        assert_eq!(err.affected_arrow(), Some("a@1"));
        assert_eq!(err.namespace.as_deref(), Some("b@1"));
    }

    #[test]
    fn a_failure_from_an_older_core_has_neither() {
        let err = error(r#"{"success":false,"error":"bad"}"#);
        assert_eq!(err.affected_arrow(), None);
        assert_eq!((err.code, err.detail, err.namespace), (None, None, None));
        assert_eq!(err.message, "bad");
    }

    #[test]
    fn a_failure_without_a_sentence_reads_as_the_status_line() {
        let err = error(r#"{"success":false,"code":"internal"}"#);
        assert_eq!(err.message, "422 Unprocessable Entity");
        assert_eq!(err.code.as_deref(), Some("internal"));
    }

    #[test]
    fn a_failure_without_an_envelope_reads_as_the_status_line() {
        assert_eq!(
            error("garbage"),
            ApiError::new("422 Unprocessable Entity", 422)
        );
    }

    #[test]
    fn a_body_that_is_not_an_envelope_reads_as_none() {
        for body in ["", "null", "garbage", "[1]", "3"] {
            assert!(Envelope::parse(body).is_none(), "{body}");
        }
    }
}
