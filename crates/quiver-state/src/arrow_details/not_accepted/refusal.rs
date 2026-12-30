use serde_json::Value;

use super::{Problem, Reason};
use crate::core_api::ApiError;
use crate::domain::ArrowTarget;
use crate::namespace::name_in;

const CODE: &str = "extension_not_accepted";
const PROBLEMS: &str = "problems";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub problems: Vec<Problem>,
}

fn problem(listed: &Value) -> Option<Problem> {
    serde_json::from_value(listed.clone())
        .inspect_err(|_| log::debug!("one of the problems of a refusal is unknown here"))
        .ok()
}

impl Refusal {
    pub fn of(
        code: &str,
        detail: Option<&Value>,
    ) -> Option<Self> {
        let detail = detail.filter(|_| code == CODE)?;
        let listed = detail.get(PROBLEMS).and_then(Value::as_array);
        Some(Self {
            problems: listed.into_iter().flatten().filter_map(problem).collect(),
        })
    }

    pub fn in_answer(answer: &ApiError) -> Option<Self> {
        let code = answer.code.as_deref()?;
        Self::of(code, answer.detail.as_deref())
    }

    pub fn with_steps_of(
        self,
        targets: &[ArrowTarget],
    ) -> Self {
        let problems = self.problems.into_iter();
        Self {
            problems: problems
                .map(|problem| problem.with_step_of(targets))
                .collect(),
        }
    }

    pub fn reason(
        &self,
        parent: Option<&str>,
        name_of: impl Fn(&str) -> Option<String>,
    ) -> Option<Reason> {
        let parent = parent.filter(|_| !self.problems.is_empty())?;
        Some(Reason {
            parent: name_of(parent).unwrap_or_else(|| name_in(parent).into()),
            problems: self.problems.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::i18n::Translator;

    const APP: &str = "github.com/acme/app@stable";

    fn name_of(namespace: &str) -> Option<String> {
        (namespace == APP).then(|| "App".into())
    }

    #[test]
    fn it_names_the_parent_and_what_does_not_fit() {
        let problems = json!([
            {"rule": "ports_not_allowed", "field": "netbridge", "message": "no"},
            {"rule": "a_rule_of_a_newer_core"},
            {"rule": "step_not_allowed", "field": "targets[linux/amd64].lifecycle.install[2].url"},
        ]);
        let other = "github.com/acme/other";
        for (parent, detail, said) in [
            (
                Some(APP),
                json!({ "problems": problems }),
                Some("App doesn't accept it: it has ports, a step isn't allowed (install)"),
            ),
            (
                Some(other),
                json!({"problems": [{"rule": "other_parent"}]}),
                Some("other doesn't accept it: it extends another arrow"),
            ),
            (None, json!({ "problems": problems }), None),
            (Some(APP), json!({"namespaces": [APP]}), None),
            (
                Some(APP),
                json!({"problems": [{"rule": "newer"}, "text"]}),
                None,
            ),
            (Some(APP), json!("no object"), None),
        ] {
            let refusal = Refusal::of(CODE, Some(&detail)).unwrap();
            let reason = refusal.reason(parent, name_of);
            let text = reason.map(|reason| reason.text(&Translator::default()));
            assert_eq!(text.as_deref(), said, "{parent:?} {detail}");
        }
    }

    #[test]
    fn another_code_or_no_detail_is_no_such_refusal() {
        let detail = json!({"problems": []});
        assert_eq!(Refusal::of("dependents_exist", Some(&detail)), None);
        assert_eq!(Refusal::of(CODE, None), None);
    }
}
