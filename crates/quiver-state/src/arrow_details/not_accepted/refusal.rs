use serde::de::DeserializeOwned;
use serde_json::Value;

use super::{Problem, Reason};
use crate::core_api::ApiError;
use crate::namespace::{is_row_of, name_in};

const CODE: &str = "extension_not_accepted";
const NAMESPACES: &str = "namespaces";
const PROBLEMS: &str = "problems";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub extensions: Vec<String>,
    pub problems: Vec<Problem>,
}

fn listed_in<T: DeserializeOwned>(
    detail: &Value,
    key: &str,
) -> Vec<T> {
    let listed = detail.get(key).and_then(Value::as_array);
    let listed = listed.into_iter().flatten().cloned();
    let read = |one| {
        serde_json::from_value(one)
            .inspect_err(|_| log::debug!("one of the {key} of a refusal is unknown here"))
            .ok()
    };
    listed.filter_map(read).collect()
}

impl Refusal {
    pub fn of(
        code: &str,
        detail: Option<&Value>,
    ) -> Option<Self> {
        let detail = detail.filter(|_| code == CODE)?;
        Some(Self {
            extensions: listed_in(detail, NAMESPACES),
            problems: listed_in(detail, PROBLEMS),
        })
    }

    pub fn in_answer(answer: &ApiError) -> Option<Self> {
        let code = answer.code.as_deref()?;
        Self::of(code, answer.detail.as_deref())
    }

    pub fn reason(
        &self,
        arrow: &str,
        parent: Option<&str>,
        name_of: impl Fn(&str) -> Option<String>,
    ) -> Option<Reason> {
        let named = |namespace: &str| {
            let name = name_of(namespace);
            name.unwrap_or_else(|| name_in(namespace).into())
        };
        if let Some(parent) = parent {
            return (!self.problems.is_empty()).then(|| Reason::ItsParent {
                parent: named(parent),
                problems: self.problems.clone(),
            });
        }
        let others = self.extensions.iter();
        let stranded: Vec<String> = others
            .filter(|extension| !is_row_of(extension, arrow))
            .map(|extension| named(extension))
            .collect();
        (!stranded.is_empty()).then_some(Reason::ItsExtensions(stranded))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::i18n::Translator;

    const APP: &str = "github.com/acme/app@stable";
    const THEME: &str = "github.com/acme/plain-theme@stable";
    const MAP: &str = "github.com/acme/small-map@stable";

    fn name_of(namespace: &str) -> Option<String> {
        let names = [(APP, "App"), (THEME, "Plain Theme")];
        let named = names.into_iter().find(|(known, _)| *known == namespace);
        named.map(|(_, name)| name.into())
    }

    #[test]
    fn it_names_the_extensions_or_the_parent_and_what_does_not_fit() {
        let problems = json!([
            {"rule": "ports_not_allowed"},
            {"rule": "a_rule_of_a_newer_core"},
            {"rule": "step_not_allowed", "method": "_install", "step": 2, "text": "Copy it"},
        ]);
        for (arrow, parent, detail, said) in [
            (
                APP,
                None,
                json!({"namespaces": [THEME], "problems": problems}),
                Some("Plain Theme would no longer fit"),
            ),
            (
                APP,
                None,
                json!({"namespaces": [THEME, MAP]}),
                Some("Plain Theme, small-map would no longer fit"),
            ),
            (APP, None, json!({"problems": problems}), None),
            (APP, None, json!({"namespaces": []}), None),
            (APP, None, json!("no object"), None),
            (
                THEME,
                Some(APP),
                json!({"namespaces": [THEME], "problems": problems}),
                Some(
                    "App doesn't accept it: it has ports, a step isn't allowed (install: Copy it)",
                ),
            ),
            (
                THEME,
                Some("github.com/acme/other"),
                json!({"problems": [{"rule": "other_parent"}]}),
                Some("other doesn't accept it: it extends another arrow"),
            ),
            (THEME, Some(APP), json!({"namespaces": [THEME]}), None),
            (
                THEME,
                Some(APP),
                json!({"problems": [{"rule": "newer"}, "text"]}),
                None,
            ),
            (THEME, None, json!({"namespaces": [THEME]}), None),
        ] {
            let refusal = Refusal::of(CODE, Some(&detail)).unwrap();
            let reason = refusal.reason(arrow, parent, name_of);
            let text = reason.map(|reason| reason.text(&Translator::default()));
            assert_eq!(text.as_deref(), said, "{arrow} {detail}");
        }
    }

    #[test]
    fn another_code_or_no_detail_is_no_such_refusal() {
        let detail = json!({"namespaces": [THEME]});
        assert_eq!(Refusal::of("dependents_exist", Some(&detail)), None);
        assert_eq!(Refusal::of(CODE, None), None);
    }
}
