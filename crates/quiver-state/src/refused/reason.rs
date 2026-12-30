use super::sentence;
use crate::core_api::ApiError;
use crate::i18n::en::arrow_page::failed_tries;
use crate::i18n::en::sidebar;
use crate::i18n::Translator;
use crate::remote::AddressProblem;
use crate::transport::http_status::GATEWAY_TIMEOUT;
use crate::Error;

fn said_by_core(
    answer: &ApiError,
    tr: &Translator,
) -> String {
    if answer.is_unanswered && answer.status != GATEWAY_TIMEOUT {
        return tr.t(sidebar::UNREACHABLE);
    }
    let status = answer.status.to_string();
    let words = answer.message.strip_prefix(&status);
    words.unwrap_or(&answer.message).to_owned()
}

pub fn reason_of(
    error: &Error,
    tr: &Translator,
) -> String {
    let said = match error {
        Error::Api(answer) => said_by_core(answer, tr),
        Error::HostChanged => tr.t(failed_tries::ANOTHER_HOST),
        Error::Unreachable(_) => tr.t(sidebar::UNREACHABLE),
        Error::PairingRefused => tr.t(failed_tries::PAIRING_REFUSED),
        Error::Certificate { .. } | Error::OnlyOverHttps { .. } => {
            AddressProblem::from(error.clone()).text(tr)
        }
        Error::Decode { .. } => error.without_what_core_said(),
        Error::NotStopped { reason: None, .. } => tr.t(failed_tries::DID_NOT_STOP),
        Error::KeychainSilent { .. } => tr.t(failed_tries::KEYCHAIN_SILENT),
        Error::Backend(message) => message.clone(),
        told_by_quiver => told_by_quiver.to_string(),
    };
    sentence(&said)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reason_has_no_code_no_json_no_address_and_no_namespace() {
        let namespace = || "github.com/acme/game@stable".to_owned();
        let host = || "h".to_owned();
        for (error, said) in [
            (
                Error::Api(ApiError::new("other arrows depend on this arrow", 422)),
                "Other arrows depend on this arrow.",
            ),
            (
                Error::Api(ApiError::new("503 Service Unavailable", 503)),
                "Service Unavailable.",
            ),
            (
                Error::Api(ApiError::unanswered(
                    "connect failed: /run/quiver.sock",
                    502,
                )),
                "Can't reach quiver.core.",
            ),
            (
                Error::Api(ApiError::transport("tcp 10.0.0.1:7420")),
                "Can't reach quiver.core.",
            ),
            (
                Error::Api(ApiError::unanswered(
                    "quiver.core did not answer in time",
                    GATEWAY_TIMEOUT,
                )),
                "quiver.core did not answer in time.",
            ),
            (
                Error::Decode {
                    what: "arrow",
                    message: "{\"a\": 1}".into(),
                },
                "Could not decode arrow.",
            ),
            (
                Error::Unreachable("tcp 10.0.0.1:7420".into()),
                "Can't reach quiver.core.",
            ),
            (
                Error::Certificate { host: host() },
                "The certificate of h isn't valid.",
            ),
            (Error::PairingRefused, "The pairing code wasn't accepted."),
            (
                Error::NotStopped {
                    namespace: namespace(),
                    reason: None,
                },
                "It didn't stop.",
            ),
            (
                Error::NotStopped {
                    namespace: namespace(),
                    reason: Some("still running after 30s".into()),
                },
                "Still running after 30s.",
            ),
            (
                Error::KeychainSilent {
                    namespace: namespace(),
                },
                "The keychain didn't answer.",
            ),
            (Error::Backend("no room left".into()), "No room left."),
            (Error::HostChanged, "Another host is in use."),
            (Error::StillInstalled, "It is installed or being installed."),
        ] {
            assert_eq!(reason_of(&error, &Translator::default()), said, "{error:?}");
        }
    }
}
