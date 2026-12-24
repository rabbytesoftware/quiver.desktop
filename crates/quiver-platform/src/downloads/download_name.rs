const FALLBACK: &str = "download";
const NUMBER_WITHOUT_A_NAME: &str = " (";
const MOST_BYTES: usize = 200;
const MOST_BYTES_OF_AN_EXTENSION: usize = 20;
const INSTEAD: char = '_';
const AT_THE_EDGES: [char; 2] = [' ', '.'];
const NOT_IN_A_NAME: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
const TURNS_THE_TEXT_AROUND: [char; 11] = [
    '\u{200e}', '\u{200f}', '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}',
    '\u{2067}', '\u{2068}', '\u{2069}',
];
const DEVICES: [&str; 4] = ["con", "prn", "aux", "nul"];
const NUMBERED_DEVICES: [&str; 2] = ["com", "lpt"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DownloadName {
    stem: String,
    ending: String,
}

impl DownloadName {
    pub fn of(suggested: &str) -> Self {
        let kept: String = suggested.chars().map(in_a_name).collect();
        let kept = kept.trim_matches(AT_THE_EDGES);
        if kept.is_empty() || suggested.starts_with(NUMBER_WITHOUT_A_NAME) {
            return Self {
                stem: FALLBACK.to_owned(),
                ending: String::new(),
            };
        }
        let (stem, ending) = split(kept);
        let stem = short(stem, MOST_BYTES).trim_end_matches(AT_THE_EDGES);
        let device = names_a_device(stem).then_some(INSTEAD);
        Self {
            stem: device.into_iter().chain(stem.chars()).collect(),
            ending: ending.to_owned(),
        }
    }

    pub fn first(&self) -> String {
        format!("{}{}", self.stem, self.ending)
    }

    pub fn numbered(
        &self,
        number: u32,
    ) -> String {
        format!("{} ({number}){}", self.stem, self.ending)
    }
}

fn in_a_name(character: char) -> char {
    let is_unwanted = character.is_control()
        || NOT_IN_A_NAME.contains(&character)
        || TURNS_THE_TEXT_AROUND.contains(&character);
    if is_unwanted {
        return INSTEAD;
    }
    character
}

fn split(name: &str) -> (&str, &str) {
    let dot = name
        .rfind('.')
        .filter(|dot| name.len() - dot <= MOST_BYTES_OF_AN_EXTENSION);
    name.split_at(dot.unwrap_or(name.len()))
}

fn short(
    text: &str,
    most: usize,
) -> &str {
    let end = (0..=most.min(text.len()))
        .rev()
        .find(|end| text.is_char_boundary(*end));
    &text[..end.unwrap_or_default()]
}

fn names_a_device(stem: &str) -> bool {
    let first = stem.split('.').next().unwrap_or(stem);
    let name = first.trim_end().to_ascii_lowercase();
    let is_numbered = NUMBERED_DEVICES.iter().any(|device| {
        name.strip_prefix(device)
            .is_some_and(|number| number.len() == 1 && number.chars().all(|n| n.is_ascii_digit()))
    });
    is_numbered || DEVICES.contains(&name.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_stays_as_it_is_unless_a_system_would_read_it_as_more() {
        for (suggested, wanted) in [
            ("chat export.json", "chat export.json"),
            ("archive.tar.gz", "archive.tar.gz"),
            ("año.txt", "año.txt"),
            ("../../.zshrc", "_.._.zshrc"),
            ("..\\..\\run.exe", "_.._run.exe"),
            (".zshrc", "zshrc"),
            ("C:run.exe", "C_run.exe"),
            ("photo.jpg:hidden", "photo.jpg_hidden"),
            ("photo\u{202e}gpj.exe", "photo_gpj.exe"),
            ("a\nb\0.txt", "a_b_.txt"),
            ("report.pdf. . ", "report.pdf"),
            ("nul", "_nul"),
            ("Com1.txt", "_Com1.txt"),
            ("con.tar.gz", "_con.tar.gz"),
            ("console.txt", "console.txt"),
            ("com10.txt", "com10.txt"),
            ("", "download"),
            ("..", "download"),
            (" (1)", "download"),
        ] {
            assert_eq!(DownloadName::of(suggested).first(), wanted, "{suggested:?}");
        }
    }

    #[test]
    fn a_long_name_is_cut_before_its_ending_and_never_inside_a_letter() {
        let long = format!("{}.json", "ñ".repeat(MOST_BYTES));
        let wanted = format!("{}.json", "ñ".repeat(MOST_BYTES / 2));
        assert_eq!(DownloadName::of(&long).first(), wanted);
        let odd = format!("a{long}");
        let wanted = format!("a{}.json", "ñ".repeat(MOST_BYTES / 2 - 1));
        assert_eq!(DownloadName::of(&odd).first(), wanted);
    }

    #[test]
    fn a_number_goes_before_the_ending() {
        assert_eq!(DownloadName::of("a.txt").numbered(2), "a (2).txt");
        assert_eq!(DownloadName::of("a").numbered(1), "a (1)");
    }
}
