use super::fence::Fence;

const LARGEST_IN_BLOCKS: usize = 48 * 1024;
const HEADING: char = '#';
const TABLE: char = '|';
const HARD_BREAKS: [&str; 2] = ["  ", "\\"];
const STARTS: [&str; 9] = ["#", ">", "|", "```", "~~~", "- ", "* ", "+ ", "<"];
const NUMBER_END: &str = ". ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadmeBlock {
    pub text: String,
    pub heading: usize,
}

fn starts_a_number(line: &str) -> bool {
    line.split_once(NUMBER_END)
        .is_some_and(|(number, _)| number.parse::<u32>().is_ok())
}

fn starts_something(line: &str) -> bool {
    let line = line.trim_start();
    line.is_empty() || STARTS.iter().any(|start| line.starts_with(start)) || starts_a_number(line)
}

fn ends_something(line: &str) -> bool {
    let start = line.trim_start();
    start.is_empty()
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

fn blocks(lines: &[String]) -> Vec<String> {
    let mut fence = Fence::default();
    let mut blocks: Vec<Vec<&str>> = vec![Vec::new()];
    for line in lines {
        let is_code = fence.holds(line);
        if !is_code && line.trim().is_empty() {
            blocks.push(Vec::new());
            continue;
        }
        if let Some(block) = blocks.last_mut() {
            block.push(line);
        }
    }
    let filled = blocks.into_iter().filter(|block| !block.is_empty());
    filled.map(|block| block.join("\n")).collect()
}

impl ReadmeBlock {
    fn new(text: String) -> Self {
        let heading = text.chars().take_while(|letter| *letter == HEADING).count();
        Self { text, heading }
    }

    pub fn all_of(source: &str) -> Vec<Self> {
        let lines = reflowed(source);
        let texts = match source.len() <= LARGEST_IN_BLOCKS {
            true => blocks(&lines),
            false => vec![lines.join("\n")],
        };
        texts.into_iter().map(Self::new).collect()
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
                vec!["# Title\nText\n- one more\n- two"],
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
        ] {
            assert_eq!(texts(source), expected, "{source}");
        }
    }

    #[test]
    fn a_block_knows_which_heading_it_starts_with() {
        let headings: Vec<usize> = ReadmeBlock::all_of("# One\n\ntext\n\n### Three")
            .into_iter()
            .map(|block| block.heading)
            .collect();
        assert_eq!(headings, [1, 0, 3]);
    }

    #[test]
    fn a_very_long_readme_stays_in_one_piece() {
        let source = "word\n\n".repeat(LARGEST_IN_BLOCKS / 6 + 1);
        assert_eq!(texts(&source).len(), 1);
    }
}
