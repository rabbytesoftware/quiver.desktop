const BULLETS: [&str; 3] = ["- ", "* ", "+ "];
const BOXES: [&str; 3] = ["[ ] ", "[x] ", "[X] "];
const NUMBER_ENDS: [char; 2] = ['.', ')'];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemMark {
    Bullet,
    Number(String),
    Box,
}

impl ItemMark {
    pub(super) fn read(line: &str) -> Option<(Self, &str)> {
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

fn numbered(line: &str) -> Option<(ItemMark, &str)> {
    let (mark, words) = line.split_once(' ')?;
    let number = mark.strip_suffix(NUMBER_ENDS)?;
    let is_number = !number.is_empty() && number.bytes().all(|digit| digit.is_ascii_digit());
    is_number.then(|| (ItemMark::Number(format!("{number}.")), words))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_of_a_list_is_told_by_its_mark() {
        let number = |number: &str| ItemMark::Number(number.into());
        for (line, expected) in [
            ("- one", Some((ItemMark::Bullet, "one"))),
            ("* one", Some((ItemMark::Bullet, "one"))),
            ("+ one", Some((ItemMark::Bullet, "one"))),
            ("12. twelve", Some((number("12."), "twelve"))),
            ("3) three", Some((number("3."), "three"))),
            ("- [x] done", Some((ItemMark::Box, "- [x] done"))),
            ("-one", None),
            ("**bold** word", None),
            ("3.5 cores", None),
            (". dot", None),
        ] {
            assert_eq!(ItemMark::read(line), expected, "{line}");
        }
    }
}
