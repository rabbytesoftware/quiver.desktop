use std::collections::BTreeSet;

use super::{string_literals, IdPattern, RustFiles, TextConstants};

const SAMPLE: &str = "any";

#[derive(Debug, Default)]
pub struct KnownIds {
    exact: BTreeSet<String>,
    patterns: Vec<IdPattern>,
}

impl KnownIds {
    pub fn of(app: &RustFiles) -> Self {
        let constants = TextConstants::of(app);
        let written = app.files.iter().flat_map(|(path, text)| {
            let literals = string_literals(text).into_iter();
            literals.flat_map(|literal| constants.written_out(path, &literal.text))
        });
        let mut known = Self::default();
        for text in written.filter(|text| IdPattern::is_written_like_one(text)) {
            known.learn(text);
        }
        known
    }

    fn learn(
        &mut self,
        text: String,
    ) {
        let pattern = IdPattern::of(&text);
        if pattern.is_exact() {
            self.exact.insert(text);
            return;
        }
        if pattern.names_something() && !self.patterns.contains(&pattern) {
            self.patterns.push(pattern);
        }
    }

    pub fn has_root(
        &self,
        root: &str,
    ) -> bool {
        let start = format!("{root}.");
        let mut patterns = self.patterns.iter();
        self.exact.iter().any(|id| id.starts_with(&start))
            || patterns.any(|pattern| pattern.start().starts_with(&start))
    }

    pub fn reports(
        &self,
        asked: &str,
    ) -> bool {
        if asked.ends_with('.') {
            return self.reports(&format!("{asked}{SAMPLE}")) || self.any_starts_with(asked);
        }
        let pattern = IdPattern::of(asked);
        if pattern.is_exact() {
            return self.is_one(asked);
        }
        self.exact.iter().any(|id| pattern.matches(id)) || self.is_one(&filled_in(asked))
    }

    fn any_starts_with(
        &self,
        start: &str,
    ) -> bool {
        self.exact.iter().any(|id| id.starts_with(start))
    }

    fn is_one(
        &self,
        id: &str,
    ) -> bool {
        self.exact.contains(id)
            || self.patterns.iter().any(|pattern| {
                let mut owners = pattern.owners_in(id).into_iter();
                let has_start = !pattern.start().is_empty();
                (has_start && pattern.matches(id)) || owners.any(|owner| self.is_one(owner))
            })
    }
}

fn filled_in(asked: &str) -> String {
    let mut text = String::new();
    let mut rest = asked;
    while let Some((before, after)) = rest.split_once('{') {
        text.push_str(before);
        text.push_str(SAMPLE);
        rest = after.split_once('}').map_or("", |(_, after)| after);
    }
    text.push_str(rest);
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known() -> KnownIds {
        let mut known = KnownIds::default();
        for id in [
            "settings.tab.engine",
            "home.library",
            "{}.tile.{}",
            "arrow.action.{}",
        ] {
            known.learn(id.to_owned());
        }
        known
    }

    #[test]
    fn an_id_is_reported_as_it_is_written_or_as_one_of_a_kind() {
        for (asked, wanted) in [
            ("settings.tab.engine", true),
            ("settings.tab.{tab}", true),
            ("settings.tab.", true),
            ("settings.tab.remote", false),
            ("arrow.action.start", true),
            ("arrow.action.", true),
            ("arrow.action", false),
            ("home.library.tile.{ns}", true),
            ("home.recents.tile.{ns}", false),
        ] {
            assert_eq!(known().reports(asked), wanted, "{asked}");
        }
    }

    #[test]
    fn a_root_is_the_first_part_of_an_id() {
        for (root, wanted) in [("settings", true), ("arrow", true), ("core", false)] {
            assert_eq!(known().has_root(root), wanted, "{root}");
        }
    }
}
