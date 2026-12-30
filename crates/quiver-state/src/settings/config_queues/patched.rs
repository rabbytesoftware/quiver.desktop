use crate::i18n::Translator;
use crate::refused::{reason_of, sentence};
use crate::settings::{ConfigView, PatchResult};

pub type Patched = crate::Result<(PatchResult, ConfigView)>;

pub fn refusal_in(
    answer: &Patched,
    tr: &Translator,
) -> Option<String> {
    let (result, _) = match answer {
        Ok(patched) => patched,
        Err(error) => return Some(reason_of(error, tr)),
    };
    let first = result.rejected.first()?;
    Some(sentence(&first.message))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::settings::Rejection;
    use crate::Error;

    fn rejecting(messages: &[&str]) -> Patched {
        let config = json!({"running": {}, "configured": {}, "defaults": {}});
        let rejected = messages.iter().map(|message| Rejection {
            key: "logger.level".into(),
            message: (*message).into(),
        });
        let result = PatchResult {
            applied: Vec::new(),
            rejected: rejected.collect(),
        };
        Ok((result, ConfigView::from_json(&config).unwrap()))
    }

    #[test]
    fn a_change_is_refused_by_an_error_or_by_its_first_rejection() {
        for (answer, refusal) in [
            (Err(Error::HostChanged), Some("Another host is in use.")),
            (rejecting(&["unusable", "too low"]), Some("Unusable.")),
            (rejecting(&[]), None),
        ] {
            let said = refusal_in(&answer, &Translator::default());
            assert_eq!(said.as_deref(), refusal);
        }
    }
}
