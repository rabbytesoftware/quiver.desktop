use super::unquoted::unquoted;

const COMMENT: char = '#';
const ITEM: &str = "- ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ManifestLine<'a> {
    pub(super) indent: usize,
    pub(super) text: &'a str,
}

impl<'a> ManifestLine<'a> {
    pub(super) fn of(line: &'a str) -> Self {
        let text = line.trim();
        Self {
            indent: line.len() - line.trim_start().len(),
            text,
        }
    }

    pub(super) fn is_blank(self) -> bool {
        self.text.is_empty()
    }

    pub(super) fn is_comment(self) -> bool {
        self.text.starts_with(COMMENT)
    }

    pub(super) fn value_of(
        self,
        key: &str,
    ) -> Option<&'a str> {
        let (name, value) = self.text.split_once(':')?;
        (unquoted(name) == key).then_some(value.trim())
    }

    pub(super) fn after_its_dash(self) -> Option<Self> {
        let text = self.text.strip_prefix(ITEM)?;
        Some(Self {
            indent: self.indent + ITEM.len(),
            text,
        })
    }
}
