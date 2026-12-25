use super::fence::Fence;
use super::ItemMark;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    pub depth: usize,
    pub mark: ItemMark,
    pub text: String,
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn depth_at(
    indent: usize,
    outer: &mut Vec<usize>,
) -> usize {
    outer.retain(|known| *known < indent);
    outer.push(indent);
    outer.len() - 1
}

impl ListItem {
    pub(super) fn all_of(block: &str) -> Vec<Self> {
        let mut items: Vec<Self> = Vec::new();
        let (mut fence, mut outer) = (Fence::default(), Vec::new());
        for line in block.lines() {
            let is_code = fence.holds(line);
            let indent = indent_of(line);
            let marked = ItemMark::read(&line[indent..]).filter(|_| !is_code);
            match (marked, items.last_mut()) {
                (Some((mark, words)), _) => items.push(Self {
                    depth: depth_at(indent, &mut outer),
                    mark,
                    text: words.into(),
                }),
                (None, Some(item)) => item.go_on(line, outer.last().copied()),
                (None, None) => {}
            }
        }
        items
    }

    fn go_on(
        &mut self,
        line: &str,
        indent: Option<usize>,
    ) {
        const UNDER_THE_WORDS: usize = 2;
        let most = indent.unwrap_or_default() + UNDER_THE_WORDS;
        self.text.push('\n');
        self.text.push_str(&line[indent_of(line).min(most)..]);
    }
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
        };
        let number = |number: &str| ItemMark::Number(number.into());
        let block = "- one\n  ```\n  - code\n  ```\n  - deeper\n    1. deepest\n- two";
        assert_eq!(
            ListItem::all_of(block),
            [
                item(0, ItemMark::Bullet, "one\n```\n- code\n```"),
                item(1, ItemMark::Bullet, "deeper"),
                item(2, number("1."), "deepest"),
                item(0, ItemMark::Bullet, "two"),
            ]
        );
    }
}
