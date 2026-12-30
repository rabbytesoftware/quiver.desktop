use serde::Deserialize;

use super::place::Place;
use super::Rule;
use crate::arrow_details::steps::step_at;
use crate::domain::ArrowTarget;
use crate::i18n::en::arrow_page::misfits;
use crate::i18n::{Params, Translator};

const NEXT: &str = ": ";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Problem {
    pub rule: Rule,
    #[serde(default)]
    pub field: String,
    #[serde(default)]
    pub message: String,
    #[serde(skip)]
    pub step: Option<String>,
}

impl Problem {
    fn title_of_its_step(
        &self,
        targets: &[ArrowTarget],
    ) -> Option<String> {
        let place = Place::read(&self.field)?;
        let target = targets
            .iter()
            .find(|target| target.platform == place.platform)?;
        let step = step_at(target, place.method, place.step?)?;
        let written = format!("{:?}", step.written()?);
        let title = step.title();
        (self.message.contains(&written) && !title.is_empty()).then(|| title.to_owned())
    }

    pub(super) fn with_step_of(
        self,
        targets: &[ArrowTarget],
    ) -> Self {
        Self {
            step: self.title_of_its_step(targets),
            ..self
        }
    }

    pub(super) fn words(
        &self,
        tr: &Translator,
    ) -> String {
        let line = tr.t(self.rule.label());
        let method = Place::read(&self.field).map(|place| place.method);
        let place = [method, self.step.as_deref()].into_iter().flatten();
        let place: Vec<&str> = place.collect();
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
    use crate::domain::ArrowLifecycle;

    const FIELD: &str = "targets[linux/amd64].lifecycle.install[1].command";

    fn read(problem: Value) -> Problem {
        serde_json::from_value(problem).unwrap()
    }

    fn words(problem: Value) -> String {
        read(problem).words(&Translator::default())
    }

    fn installing(platform: &str) -> ArrowTarget {
        let steps = json!([
            {"type": "run", "title": "Look", "command": "ls", "elevated": false, "timeout": ""},
            {"type": "run", "title": "Copy it", "command": "cp \"a\" b", "elevated": false, "timeout": ""},
        ]);
        ArrowTarget {
            platform: platform.into(),
            lifecycle: ArrowLifecycle {
                install: serde_json::from_value(steps).unwrap(),
                ..ArrowLifecycle::default()
            },
            ..ArrowTarget::default()
        }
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
            (
                "release_not_plain",
                "its version has characters that aren't allowed",
            ),
        ] {
            assert_eq!(words(json!({"rule": rule})), said);
        }
    }

    #[test]
    fn it_names_the_method_where_core_does() {
        for (field, said) in [
            (
                "targets[linux/amd64].methods.backup",
                "a method isn't allowed (backup)",
            ),
            ("targets[linux/amd64]", "a method isn't allowed"),
            ("", "a method isn't allowed"),
        ] {
            let problem = json!({"rule": "method_not_allowed", "field": field, "message": "no"});
            assert_eq!(words(problem), said, "{field}");
        }
    }

    #[test]
    fn a_step_is_named_only_when_it_is_the_one_core_quotes() {
        let named = "a step isn't allowed (install: Copy it)";
        let bare = "a step isn't allowed (install)";
        for (platform, message, said) in [
            (
                "linux/amd64",
                r#""cp \"a\" b" fits none of the texts"#,
                named,
            ),
            ("linux/amd64", r#""mv a b" fits none of the texts"#, bare),
            (
                "darwin/arm64",
                r#""cp \"a\" b" fits none of the texts"#,
                bare,
            ),
        ] {
            let problem = json!({"rule": "step_not_allowed", "field": FIELD, "message": message});
            let problem = read(problem).with_step_of(&[installing(platform)]);
            assert_eq!(problem.words(&Translator::default()), said, "{message}");
        }
    }
}
