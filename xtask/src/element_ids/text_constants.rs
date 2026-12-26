use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{string_literals, RustFiles};

type Places = BTreeMap<PathBuf, String>;

#[derive(Debug, Default)]
pub struct TextConstants {
    values: BTreeMap<String, Places>,
}

impl TextConstants {
    pub fn of(sources: &RustFiles) -> Self {
        let mut constants = Self::default();
        for (path, text) in &sources.files {
            for literal in string_literals(text) {
                if let Some(name) = name_before(&text[..literal.begins]) {
                    let places = constants.values.entry(name.to_owned()).or_default();
                    places.insert(path.clone(), literal.text);
                }
            }
        }
        constants
    }

    pub fn has(
        &self,
        name: &str,
    ) -> bool {
        self.values.contains_key(name)
    }

    pub fn written_out(
        &self,
        path: &Path,
        text: &str,
    ) -> Vec<String> {
        let named = placeholders(text)
            .into_iter()
            .find_map(|name| Some((name, self.values.get(name)?)));
        let Some((name, places)) = named else {
            return vec![text.to_owned()];
        };
        let values: Vec<&String> = match places.get(path) {
            Some(own) => vec![own],
            None => places.values().collect(),
        };
        let place = format!("{{{name}}}");
        values
            .into_iter()
            .filter(|value| !value.contains(&place))
            .flat_map(|value| self.written_out(path, &text.replace(&place, value)))
            .collect()
    }
}

fn placeholders(text: &str) -> Vec<&str> {
    let after_braces = text.split('{').skip(1);
    after_braces
        .filter_map(|rest| rest.split_once('}'))
        .map(|(name, _)| name)
        .collect()
}

fn name_before(source: &str) -> Option<&str> {
    let declared = source.trim_end().strip_suffix('=')?.trim_end();
    let (name, kind) = declared.rsplit_once(':')?;
    let is_text = matches!(kind.trim(), "&str" | "&'static str");
    let (_, name) = name.rsplit_once("const ")?;
    is_text.then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_constant_is_written_out_with_the_value_of_its_own_file_first() {
        let files = [
            (
                "a.rs",
                r#"const ID: &str = "a"; const PAGE: &str = "{ID}.page";"#,
            ),
            ("b.rs", "pub(super) const ID: &'static str =\n    \"b\";"),
            ("c.rs", ""),
        ];
        let files = files.map(|(path, text)| (PathBuf::from(path), text.to_owned()));
        let constants = TextConstants::of(&RustFiles {
            files: files.into(),
        });
        for (path, text, wanted) in [
            ("a.rs", "{ID}.x", vec!["a.x"]),
            ("b.rs", "{ID}.x.{id}", vec!["b.x.{id}"]),
            ("c.rs", "{ID}.x", vec!["a.x", "b.x"]),
            ("a.rs", "{PAGE}", vec!["a.page"]),
            ("c.rs", "plain", vec!["plain"]),
        ] {
            assert_eq!(
                constants.written_out(Path::new(path), text),
                wanted,
                "{path} {text}"
            );
        }
    }
}
