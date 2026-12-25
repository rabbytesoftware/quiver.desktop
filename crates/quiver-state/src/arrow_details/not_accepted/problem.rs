use serde::Deserialize;

use super::Rule;
use crate::i18n::en::arrow_page::misfits;
use crate::i18n::{Params, Translator};

const OWN_METHOD: char = '_';
const NEXT: &str = ": ";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Problem {
    pub rule: Rule,
    pub method: Option<String>,
    pub text: Option<String>,
}

impl Problem {
    pub(super) fn words(
        &self,
        tr: &Translator,
    ) -> String {
        let line = tr.t(self.rule.label());
        let method = self.method.as_deref();
        let method = method.map(|method| method.trim_start_matches(OWN_METHOD));
        let place = [method, self.text.as_deref()].into_iter().flatten();
        let place: Vec<&str> = place.filter(|part| !part.is_empty()).collect();
        if place.is_empty() {
            return line;
        }
        let params = Params::new()
            .with("line", line)
            .with("place", place.join(NEXT));
        tr.t_with(misfits::PLACE, &params)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::*;

    fn words(problem: Value) -> String {
        let problem: Problem = serde_json::from_value(problem).unwrap();
        problem.words(&Translator::default())
    }

    #[test]
    fn each_rule_has_its_words() {
        for (rule, said) in [
            ("other_parent", "it extends another arrow"),
            ("unknown_extension_type", "its type is unknown there"),
            ("variables_not_allowed", "it has variables"),
            ("ports_not_allowed", "it has ports"),
            ("dependencies_not_allowed", "it has dependencies"),
            ("expose_not_allowed", "it adds apps or commands"),
            ("extensions_not_allowed", "it has extensions of its own"),
            ("method_not_allowed", "a method isn't allowed"),
            ("step_not_allowed", "a step isn't allowed"),
            ("elevated_not_allowed", "a step needs administrator rights"),
            ("ui_not_allowed", "it has an interface"),
            ("outside_folder", "a path is outside its folder"),
        ] {
            assert_eq!(words(json!({"rule": rule})), said);
        }
    }

    #[test]
    fn it_names_the_method_and_the_step_where_core_does() {
        for (problem, said) in [
            (
                json!({"rule": "method_not_allowed", "method": "backup"}),
                "a method isn't allowed (backup)",
            ),
            (
                json!({"rule": "step_not_allowed", "method": "_install", "step": 1, "text": "Copy it"}),
                "a step isn't allowed (install: Copy it)",
            ),
            (
                json!({"rule": "outside_folder", "text": "../maps"}),
                "a path is outside its folder (../maps)",
            ),
            (
                json!({"rule": "ports_not_allowed", "method": "", "text": ""}),
                "it has ports",
            ),
        ] {
            assert_eq!(words(problem), said);
        }
    }
}
