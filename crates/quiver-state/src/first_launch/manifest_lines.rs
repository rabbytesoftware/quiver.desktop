use super::manifest_line::ManifestLine;
use super::unquoted::unquoted;

const LIST: [char; 2] = ['[', ']'];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct ManifestLines<'a>(Vec<ManifestLine<'a>>);

impl<'a> ManifestLines<'a> {
    pub(super) fn of(source: &'a str) -> Self {
        let lines = source.lines().map(ManifestLine::of);
        Self(lines.filter(|line| line.is_filled()).collect())
    }

    fn outer(&self) -> impl Iterator<Item = (usize, ManifestLine<'a>)> + '_ {
        let indent = self.0.first().map(|line| line.indent);
        let lines = self.0.iter().copied().enumerate();
        lines.filter(move |(_, line)| Some(line.indent) == indent)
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
        Self(below.take_while(|line| line.indent > indent).collect())
    }

    pub(super) fn text(
        &self,
        key: &str,
    ) -> Option<String> {
        let (_, value) = self.find(key)?;
        Some(unquoted(value).to_owned())
    }

    pub(super) fn list(
        &self,
        key: &str,
    ) -> Vec<String> {
        let Some((_, value)) = self.find(key) else {
            return Vec::new();
        };
        let items = value.trim_matches(LIST).split(',').map(str::trim);
        let items = items.filter(|item| !item.is_empty());
        items.map(|item| unquoted(item).to_owned()).collect()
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
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"
schema: "arrow@v0"

metadata:
  name: "One"
  tags: ["one", "two"]
  none: []
  url: "https://example.test/a"

variables:
  - name: "FIRST"
    default: 'say "hello"'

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
        assert_eq!(metadata.list("tags"), ["one", "two"]);
        assert_eq!(metadata.list("none"), Vec::<String>::new());
        assert_eq!(metadata.list("nothing"), Vec::<String>::new());
        assert_eq!(metadata.text("schema"), None);
        assert_eq!(lines.text("name"), None);
        assert_eq!(lines.under("nothing"), ManifestLines::default());
        let any = lines.under("targets").under("*");
        assert_eq!(any.text("needs").as_deref(), Some("1"));
    }

    #[test]
    fn the_line_ends_of_windows_change_nothing() {
        let on_windows = MANIFEST.replace('\n', "\r\n");
        assert_eq!(ManifestLines::of(&on_windows), ManifestLines::of(MANIFEST));
    }

    #[test]
    fn a_list_gives_its_items_without_their_quotes() {
        let items = ManifestLines::of(MANIFEST).under("variables").items();
        let read = |item: &ManifestLines<'_>| ["name", "default"].map(|key| item.text(key));
        let found: Vec<_> = items.iter().map(read).collect();
        let text = |text: &str| Some(text.to_owned());
        assert_eq!(
            found,
            [
                [text("FIRST"), text("say \"hello\"")],
                [text("SECOND"), None]
            ]
        );
    }
}
