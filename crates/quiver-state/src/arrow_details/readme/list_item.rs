use super::fence::Fence;
use super::inline::pieces_with_code;
use super::list_level::ListLevel;
use super::readme_block::is_a_paragraph;
use super::{InlinePiece, ItemMark};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    pub depth: usize,
    pub mark: ItemMark,
    pub text: String,
    pub with_code: Option<Vec<InlinePiece>>,
}

pub(super) fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start_matches([' ', '\t']).len()
}

fn enter(
    outer: &mut Vec<ListLevel>,
    indent: usize,
) {
    outer.retain(|level| level.indent <= indent);
    if outer.last().is_none_or(|level| level.indent < indent) {
        outer.push(ListLevel {
            indent,
            last_number: None,
        });
    }
}

impl ListItem {
    pub(super) fn all_of(block: &str) -> Vec<Self> {
        let mut items: Vec<Self> = Vec::new();
        let (mut fence, mut outer) = (Fence::default(), Vec::new());
        for line in block.lines() {
            let is_code = fence.holds(line);
            let indent = indent_of(line);
            let marked = ItemMark::read(&line[indent..]).filter(|_| !is_code);
            let Some((mark, words)) = marked else {
                go_on(&mut items, line, outer.last());
                continue;
            };
            enter(&mut outer, indent);
            if let Some(level) = outer.last_mut() {
                level.count(&mark);
            }
            let number = outer.last().and_then(|level| level.last_number);
            items.push(Self {
                depth: outer.len() - 1,
                mark: number.map_or(mark, ItemMark::Number),
                text: words.into(),
                with_code: None,
            });
        }
        for item in &mut items {
            item.with_code = item.words_with_code();
        }
        items
    }

    pub(super) fn last_number(items: &[Self]) -> Option<usize> {
        let last = items.iter().rfind(|item| item.depth == 0)?;
        match last.mark {
            ItemMark::Number(number) => Some(number),
            ItemMark::Bullet | ItemMark::Box => None,
        }
    }

    pub(super) fn number_after(
        items: &mut [Self],
        last: usize,
    ) {
        let numbered = items.iter_mut().filter(|item| item.depth == 0);
        let numbers = numbered.filter_map(|item| match &mut item.mark {
            ItemMark::Number(number) => Some(number),
            ItemMark::Bullet | ItemMark::Box => None,
        });
        for (number, next) in numbers.zip(last + 1..) {
            *number = next;
        }
    }

    fn words_with_code(&self) -> Option<Vec<InlinePiece>> {
        let is_a_line_of_words = self.mark != ItemMark::Box && is_a_paragraph(&self.text);
        is_a_line_of_words.then(|| pieces_with_code(&self.text))?
    }
}

fn go_on(
    items: &mut [ListItem],
    line: &str,
    level: Option<&ListLevel>,
) {
    const UNDER_THE_WORDS: usize = 2;
    let (Some(item), Some(level)) = (items.last_mut(), level) else {
        return;
    };
    let most = level.indent + UNDER_THE_WORDS;
    item.text.push('\n');
    item.text.push_str(&line[indent_of(line).min(most)..]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_knows_how_deep_each_item_is_and_what_belongs_to_it() {
        let item = |depth, mark, text: &str| ListItem {
            depth,
            mark,
            text: text.into(),
            with_code: None,
        };
        let block = "- one\n  ```\n  - code\n  ```\n  - deeper\n    1. deepest\n- two";
        assert_eq!(
            ListItem::all_of(block),
            [
                item(0, ItemMark::Bullet, "one\n```\n- code\n```"),
                item(1, ItemMark::Bullet, "deeper"),
                item(2, ItemMark::Number(1), "deepest"),
                item(0, ItemMark::Bullet, "two"),
            ]
        );
    }

    #[test]
    fn numbers_go_on_from_the_first_whatever_is_written() {
        let marks = |block: &str| -> Vec<ItemMark> {
            let items = ListItem::all_of(block).into_iter();
            items.map(|item| item.mark).collect()
        };
        let numbers = |numbers: &[usize]| -> Vec<ItemMark> {
            numbers.iter().copied().map(ItemMark::Number).collect()
        };
        assert_eq!(marks("1. a\n1. b\n1. c"), numbers(&[1, 2, 3]));
        assert_eq!(marks("4. a\n4. b"), numbers(&[4, 5]));
        let nested = "1. a\n   1. b\n   1. c\n1. d\n   1. e";
        assert_eq!(marks(nested), numbers(&[1, 1, 2, 2, 1]));
    }

    #[test]
    fn wide_spaces_belong_to_the_words() {
        for (block, text) in [
            ("- a  \n \u{a0}x", "a  \n\u{a0}x"),
            ("- a\n  ```\n\u{3000}x\n  ```", "a\n```\n\u{3000}x\n```"),
        ] {
            assert_eq!(ListItem::all_of(block)[0].text, text);
        }
    }
}
