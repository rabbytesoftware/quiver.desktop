use serde_json::Value;

use super::Reason;
use crate::namespace::{is_row_of, name_in};

const CODE: &str = "extension_not_accepted";
const NAMESPACES: &str = "namespaces";
const PROBLEMS: &str = "problems";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub extensions: Vec<String>,
    pub problems: Vec<String>,
}

fn texts_in(
    detail: &Value,
    key: &str,
) -> Vec<String> {
    let listed = detail.get(key).and_then(Value::as_array);
    let texts = listed.into_iter().flatten().filter_map(Value::as_str);
    texts.map(Into::into).collect()
}

impl Refusal {
    pub fn of(
        code: &str,
        detail: Option<&Value>,
    ) -> Option<Self> {
        let detail = detail.filter(|_| code == CODE)?;
        Some(Self {
            extensions: texts_in(detail, NAMESPACES),
            problems: texts_in(detail, PROBLEMS),
        })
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
        let problems = ["themes: step 2 is missing", "themes: no folder"];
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
                Some("App doesn't accept it: themes: step 2 is missing, themes: no folder"),
            ),
            (
                THEME,
                Some("github.com/acme/other"),
                json!({"problems": ["no maps"]}),
                Some("other doesn't accept it: no maps"),
            ),
            (THEME, Some(APP), json!({"namespaces": [THEME]}), None),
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
