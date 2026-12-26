use super::fence::Fence;
use super::inline::pieces_with_code;
use super::list_item::indent_of;
use super::rule::is_a_rule;
use super::{BlockKind, InlinePiece, ItemMark, ListItem};

const LARGEST_IN_BLOCKS: usize = 48 * 1024;
const HEADING: char = '#';
const TABLE: char = '|';
const HARD_BREAKS: [&str; 2] = ["  ", "\\"];
const STARTS: [&str; 6] = ["#", ">", "|", "```", "~~~", "<"];
const DEEPEST_HEADING: usize = 6;
const INDENTED_CODE: usize = 4;
const FIRST: usize = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadmeBlock {
    pub text: String,
    pub kind: BlockKind,
}

fn starts_an_item(line: &str) -> bool {
    ItemMark::read(&line[indent_of(line)..]).is_some()
}

fn starts_a_list(line: &str) -> bool {
    let is_a_first = |mark| !matches!(mark, ItemMark::Number(number) if number != FIRST);
    ItemMark::read(line).is_some_and(|(mark, _)| is_a_first(mark))
}

pub(super) fn is_a_paragraph(text: &str) -> bool {
    indent_of(text) < INDENTED_CODE && !starts_something(text)
}

fn with_code(text: &str) -> Option<Vec<InlinePiece>> {
    is_a_paragraph(text).then(|| pieces_with_code(text))?
}

fn is_a_list(text: &str) -> bool {
    indent_of(text) < INDENTED_CODE && starts_an_item(text)
}

fn level_of(line: &str) -> Option<usize> {
    let words = line.trim_start_matches(HEADING);
    let level = line.len() - words.len();
    let is_heading = (1..=DEEPEST_HEADING).contains(&level) && words.starts_with(' ');
    is_heading.then_some(level)
}

fn is_after_a_heading(block: &[&str]) -> bool {
    block.first().is_some_and(|first| level_of(first).is_some())
}

fn stands_apart(
    line: &str,
    block: &[&str],
) -> bool {
    let Some(first) = block.first() else {
        return false;
    };
    level_of(line).is_some() || (starts_a_list(line) && !starts_an_item(first))
}

fn starts_something(line: &str) -> bool {
    let line = line.trim_start();
    line.is_empty()
        || is_a_rule(line)
        || STARTS.iter().any(|start| line.starts_with(start))
        || starts_an_item(line)
}

fn ends_something(line: &str) -> bool {
    let start = line.trim_start();
    start.is_empty()
        || is_a_rule(start)
        || start.starts_with([HEADING, TABLE])
        || HARD_BREAKS.iter().any(|end| line.ends_with(end))
}

fn reflowed(source: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut fence = Fence::default();
    let mut can_go_on = false;
    for line in source.lines() {
        let is_code = fence.holds(line);
        match lines.last_mut() {
            Some(last) if can_go_on && !is_code && !starts_something(line) => {
                last.push(' ');
                last.push_str(line.trim_start());
            }
            _ => lines.push(line.to_string()),
        }
        can_go_on = !is_code && !ends_something(line);
    }
    lines
}

fn blocks_of(lines: &[String]) -> Vec<String> {
    let mut fence = Fence::default();
    let mut blocks: Vec<Vec<&str>> = vec![Vec::new()];
    for line in lines {
        let is_code = fence.holds(line);
        if !is_code && line.trim().is_empty() {
            blocks.push(Vec::new());
            continue;
        }
        match blocks.last_mut() {
            Some(block) if is_after_a_heading(block) => blocks.push(vec![line]),
            Some(block) if is_code || !stands_apart(line, block) => block.push(line),
            _ => blocks.push(vec![line]),
        }
    }
    let filled = blocks.into_iter().filter(|block| !block.is_empty());
    filled.map(|block| block.join("\n")).collect()
}

impl ReadmeBlock {
    fn new(text: String) -> Self {
        let kind = match level_of(&text) {
            Some(level) => BlockKind::Heading(level),
            None if is_a_list(&text) => BlockKind::List(ListItem::all_of(&text)),
            None if text.starts_with(TABLE) => BlockKind::Table,
            None => with_code(&text).map_or(BlockKind::Text, BlockKind::WithCode),
        };
        Self { text, kind }
    }

    fn going_on_after(
        mut self,
        before: Option<&Self>,
    ) -> Self {
        let last = match before.map(|before| &before.kind) {
            Some(BlockKind::List(items)) => ListItem::last_number(items),
            _ => None,
        };
        if let (Some(last), BlockKind::List(items)) = (last, &mut self.kind) {
            ListItem::number_after(items, last);
        }
        self
    }

    pub fn all_of(source: &str) -> Vec<Self> {
        let lines = reflowed(source);
        if source.len() > LARGEST_IN_BLOCKS {
            return vec![Self {
                text: lines.join("\n"),
                kind: BlockKind::Text,
            }];
        }
        let mut blocks: Vec<Self> = Vec::new();
        for text in blocks_of(&lines) {
            let block = Self::new(text).going_on_after(blocks.last());
            blocks.push(block);
        }
        blocks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(source: &str) -> Vec<String> {
        let blocks = ReadmeBlock::all_of(source).into_iter();
        blocks.map(|block| block.text).collect()
    }

    #[test]
    fn a_wrapped_paragraph_becomes_one_line_and_everything_else_keeps_its_lines() {
        for (source, expected) in [
            (
                "An arrow with an update\nmethod, for the spec.\n\nNext.",
                vec!["An arrow with an update method, for the spec.", "Next."],
            ),
            (
                "# Title\nText\n- one\n  more\n- two",
                vec!["# Title", "Text", "- one more\n- two"],
            ),
            (
                "```\na\n\nb\n```\nafter\nit",
                vec!["```\na\n\nb\n```\nafter it"],
            ),
            ("~~~\n```\na\n\n~~~", vec!["~~~\n```\na\n\n~~~"]),
            ("| a |\n| b |\nnext", vec!["| a |\n| b |\nnext"]),
            ("hard  \nbreak\\\nhere", vec!["hard  \nbreak\\\nhere"]),
            ("1. one\n2. two\nmore", vec!["1. one\n2. two more"]),
            (" \n\n", vec![]),
            (
                "## Install\n```sh\n# run\nnpm i\n```",
                vec!["## Install", "```sh\n# run\nnpm i\n```"],
            ),
            (
                "released in\n2024. It was big",
                vec!["released in\n2024. It was big"],
            ),
            ("text\n1. one", vec!["text", "1. one"]),
            ("text `x`\n* * *\nmore", vec!["text `x`\n* * *\nmore"]),
            ("text\n\n* * *", vec!["text", "* * *"]),
        ] {
            assert_eq!(texts(source), expected, "{source}");
        }
    }

    #[test]
    fn a_block_knows_what_it_is() {
        let source = "# One\ntext\n### Three\n#tag\n\n- item\n\n| a |\n| - |\n\n    - code";
        let kinds: Vec<BlockKind> = ReadmeBlock::all_of(source)
            .into_iter()
            .map(|block| block.kind)
            .collect();
        assert_eq!(
            kinds,
            [
                BlockKind::Heading(1),
                BlockKind::Text,
                BlockKind::Heading(3),
                BlockKind::Text,
                BlockKind::List(ListItem::all_of("- item")),
                BlockKind::Table,
                BlockKind::Text,
            ]
        );
    }

    #[test]
    fn a_numbered_list_goes_on_over_an_empty_line() {
        let marks = |source: &str| -> Vec<ItemMark> {
            let blocks = ReadmeBlock::all_of(source).into_iter();
            let items = blocks.flat_map(|block| match block.kind {
                BlockKind::List(items) => items,
                _ => Vec::new(),
            });
            items.map(|item| item.mark).collect()
        };
        let numbers = [1, 2, 3].map(ItemMark::Number);
        assert_eq!(marks("1. a\n\n1. b\n\n1. c"), numbers);
        assert_eq!(marks("1. a\n2. b\n\n3. c"), numbers);
        let after_a_bullet = [ItemMark::Number(1), ItemMark::Bullet, ItemMark::Number(1)];
        assert_eq!(marks("1. a\n\n- b\n1. c"), after_a_bullet);
        assert_eq!(marks("1. a\n\ntext\n\n1. b"), [1, 1].map(ItemMark::Number));
    }

    #[test]
    fn the_line_ends_of_windows_change_nothing() {
        let source = "# Title\nwrapped\ntext `code`\n\n- one\n  more\n- [x] two\n\n\
                      hard  \nbreak\\\nhere\n\n```sh\n# run\n\nnpm i\n```\n\n| a |\n| - |\n";
        let on_windows = source.replace('\n', "\r\n");
        assert_eq!(
            ReadmeBlock::all_of(&on_windows),
            ReadmeBlock::all_of(source)
        );
    }

    #[test]
    fn a_very_long_readme_stays_in_one_piece() {
        let source = "word\n\n".repeat(LARGEST_IN_BLOCKS / 6 + 1);
        assert_eq!(texts(&source).len(), 1);
    }
}
