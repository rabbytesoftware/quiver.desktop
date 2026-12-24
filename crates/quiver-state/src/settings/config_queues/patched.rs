use crate::settings::{ConfigView, PatchResult};

pub type Patched = Result<(PatchResult, ConfigView), String>;

pub fn refusal_in(answer: Patched) -> Option<String> {
    let (result, _) = match answer {
        Ok(patched) => patched,
        Err(message) => return Some(message),
    };
    let first = result.rejected.into_iter().next()?;
    Some(first.message)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::settings::Rejection;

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
            (Err("no answer".to_owned()), Some("no answer")),
            (rejecting(&["unusable", "too low"]), Some("unusable")),
            (rejecting(&[]), None),
        ] {
            assert_eq!(refusal_in(answer).as_deref(), refusal);
        }
    }
}
