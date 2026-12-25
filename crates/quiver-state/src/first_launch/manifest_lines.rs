use super::manifest_line::ManifestLine;
use super::unquoted::unquoted;

const FOLDED: &str = ">-";
const PARAGRAPH: &str = "\n";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct ManifestLines<'a>(Vec<ManifestLine<'a>>);

impl<'a> ManifestLines<'a> {
    pub(super) fn of(source: &'a str) -> Self {
        let lines = source.lines().map(ManifestLine::of);
        Self(lines.filter(|line| !line.is_comment()).collect())
    }

    fn outer(&self) -> impl Iterator<Item = (usize, ManifestLine<'a>)> + '_ {
        let mut filled = self.0.iter().filter(|line| !line.is_blank());
        let indent = filled.next().map(|line| line.indent);
        let lines = self.0.iter().copied().enumerate();
        lines.filter(move |(_, line)| !line.is_blank() && Some(line.indent) == indent)
    }

    fn find(
        &self,
        key: &str,
    ) -> Option<(usize, &'a str)> {
        self.outer()
            .find_map(|(index, line)| Some((index, line.value_of(key)?)))
    }

    pub(super) fn under(
        &self,
        key: &str,
    ) -> Self {
        let Some((index, _)) = self.find(key) else {
            return Self::default();
        };
        let indent = self.0[index].indent;
        let below = self.0[index + 1..].iter().copied();
        Self(
            below
                .take_while(|line| line.is_blank() || line.indent > indent)
                .collect(),
        )
    }

    pub(super) fn text(
        &self,
        key: &str,
    ) -> Option<String> {
        match self.find(key)?.1 {
            FOLDED => Some(self.under(key).folded()),
            value => Some(unquoted(value).to_owned()),
        }
    }

    pub(super) fn items(&self) -> Vec<Self> {
        let starts: Vec<usize> = self.outer().map(|(index, _)| index).collect();
        let ends = starts.iter().copied().skip(1).chain([self.0.len()]);
        let ranges = starts.iter().copied().zip(ends);
        ranges
            .filter_map(|(start, end)| {
                let first = self.0[start].after_its_dash()?;
                let rest = self.0[start + 1..end].iter().copied();
                Some(Self([first].into_iter().chain(rest).collect()))
            })
            .collect()
    }

    fn folded(&self) -> String {
        let paragraphs = self.0.split(|line| line.is_blank());
        let paragraphs = paragraphs.filter(|lines| !lines.is_empty()).map(|lines| {
            let words: Vec<&str> = lines.iter().map(|line| line.text).collect();
            words.join(" ")
        });
        paragraphs.collect::<Vec<_>>().join(PARAGRAPH)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"
schema: "arrow@v0"

metadata:
  # name: "Not this"
  name: "One"
  url: "https://example.test/a"

variables:
  - name: "FIRST"
    description: >-
      Two lines
      of one: "text".

      And another.
    default: 'say "hello"'
  # Between two.
  - name: "SECOND"

targets:
  "*":
    needs: 1
"#;

    #[test]
    fn a_key_is_found_only_in_its_own_block() {
        let lines = ManifestLines::of(MANIFEST);
        let metadata = lines.under("metadata");
        assert_eq!(metadata.text("name").as_deref(), Some("One"));
        assert_eq!(
            metadata.text("url").as_deref(),
            Some("https://example.test/a")
        );
        assert_eq!(metadata.text("schema"), None);
        assert_eq!(lines.text("name"), None);
        assert_eq!(lines.under("nothing"), ManifestLines::default());
        let any = lines.under("targets").under("*");
        assert_eq!(any.text("needs").as_deref(), Some("1"));
    }

    #[test]
    fn a_list_gives_its_items_with_quotes_and_folds_undone() {
        let items = ManifestLines::of(MANIFEST).under("variables").items();
        let read = |item: &ManifestLines<'_>| {
            ["name", "description", "default"].map(|key| item.text(key).unwrap_or_default())
        };
        let found: Vec<[String; 3]> = items.iter().map(read).collect();
        let expected = [
            [
                "FIRST",
                "Two lines of one: \"text\".\nAnd another.",
                "say \"hello\"",
            ],
            ["SECOND", "", ""],
        ];
        assert_eq!(found, expected.map(|item| item.map(String::from)));
    }
}
