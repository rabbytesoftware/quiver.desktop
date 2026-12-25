const BULLETS: [&str; 3] = ["- ", "* ", "+ "];
const BOXES: [&str; 3] = ["[ ] ", "[x] ", "[X] "];
const NUMBER_ENDS: [char; 2] = ['.', ')'];
const RULES: [char; 2] = ['-', '*'];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemMark {
    Bullet,
    Number(usize),
    Box,
}

impl ItemMark {
    pub(super) fn read(line: &str) -> Option<(Self, &str)> {
        if is_a_rule(line) {
            return None;
        }
        let bullet = BULLETS.iter().find_map(|mark| line.strip_prefix(mark));
        let Some(words) = bullet else {
            return numbered(line);
        };
        let has_box = BOXES.iter().any(|start| words.starts_with(start));
        match has_box {
            true => Some((Self::Box, line)),
            false => Some((Self::Bullet, words)),
        }
    }
}

fn is_a_rule(line: &str) -> bool {
    const LEAST: usize = 3;
    RULES.iter().any(|mark| {
        let marks = line.chars().filter(|letter| !letter.is_whitespace());
        marks.clone().count() >= LEAST && marks.clone().all(|letter| letter == *mark)
    })
}

fn numbered(line: &str) -> Option<(ItemMark, &str)> {
    let (mark, words) = line.split_once(' ')?;
    let number = mark.strip_suffix(NUMBER_ENDS)?;
    let is_number = number.bytes().all(|digit| digit.is_ascii_digit());
    let number = number.parse().ok().filter(|_| is_number)?;
    Some((ItemMark::Number(number), words))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_of_a_list_is_told_by_its_mark() {
        for (line, expected) in [
            ("- one", Some((ItemMark::Bullet, "one"))),
            ("* one", Some((ItemMark::Bullet, "one"))),
            ("+ one", Some((ItemMark::Bullet, "one"))),
            ("12. twelve", Some((ItemMark::Number(12), "twelve"))),
            ("3) three", Some((ItemMark::Number(3), "three"))),
            ("- [x] done", Some((ItemMark::Box, "- [x] done"))),
            ("-one", None),
            ("- - -", None),
            ("* * *", None),
            ("+5. more", None),
            ("**bold** word", None),
            ("3.5 cores", None),
            (". dot", None),
        ] {
            assert_eq!(ItemMark::read(line), expected, "{line}");
        }
    }
}
