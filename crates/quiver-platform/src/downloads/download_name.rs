use crate::paths::Os;

const FALLBACK: &str = "download";
const MOST_BYTES: usize = 200;
const MOST_BYTES_OF_AN_EXTENSION: usize = 20;
const INSTEAD: char = '_';
const AT_THE_EDGES: [char; 2] = [' ', '.'];
const NOT_IN_A_NAME: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
const NOT_SEEN_IN_A_NAME: [char; 16] = [
    '\u{061c}', '\u{200b}', '\u{200e}', '\u{200f}', '\u{2028}', '\u{2029}', '\u{202a}', '\u{202b}',
    '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}', '\u{feff}',
];
const DEVICES: [&str; 6] = ["con", "prn", "aux", "nul", "conin$", "conout$"];
const NUMBERED_DEVICES: [&str; 2] = ["com", "lpt"];
const RAISED_DIGITS: [char; 3] = ['\u{b9}', '\u{b2}', '\u{b3}'];
const WINDOWS_FOLLOWS: [&str; 5] = [".lnk", ".url", ".scf", ".local", ".library-ms"];
const FOLLOWED_BY_NOTHING: &str = ".download";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DownloadName {
    stem: String,
    ending: String,
}

impl DownloadName {
    pub fn of(
        suggested: &str,
        os: Os,
    ) -> Self {
        let kept: String = suggested.chars().map(in_a_name).collect();
        let kept = kept.trim_matches(AT_THE_EDGES);
        if kept.is_empty() {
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
            ending: harmless(ending, os).to_owned(),
        }
    }

    pub fn first(
        &self,
        room: usize,
    ) -> Option<String> {
        self.with("", room)
    }

    pub fn numbered(
        &self,
        number: u32,
        room: usize,
    ) -> Option<String> {
        self.with(&format!(" ({number})"), room)
    }

    fn with(
        &self,
        number: &str,
        room: usize,
    ) -> Option<String> {
        let left = room.checked_sub(units(number) + units(&self.ending))?;
        let stem = beginning(&self.stem, left).trim_end_matches(AT_THE_EDGES);
        if stem.is_empty() {
            return None;
        }
        Some(format!("{stem}{number}{}", self.ending))
    }
}

pub(super) fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

fn beginning(
    text: &str,
    most_units: usize,
) -> &str {
    let mut used = 0;
    let end = text.char_indices().find_map(|(at, character)| {
        used += character.len_utf16();
        (used > most_units).then_some(at)
    });
    &text[..end.unwrap_or(text.len())]
}

fn harmless(
    ending: &str,
    os: Os,
) -> &str {
    let is_followed = WINDOWS_FOLLOWS
        .iter()
        .any(|followed| followed.eq_ignore_ascii_case(ending));
    if os == Os::Windows && is_followed {
        return FOLLOWED_BY_NOTHING;
    }
    ending
}

fn in_a_name(character: char) -> char {
    let is_unwanted = character.is_control()
        || NOT_IN_A_NAME.contains(&character)
        || NOT_SEEN_IN_A_NAME.contains(&character);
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
    let is_numbered = NUMBERED_DEVICES
        .iter()
        .filter_map(|device| name.strip_prefix(device))
        .any(is_one_digit);
    is_numbered || DEVICES.contains(&name.as_str())
}

fn is_one_digit(text: &str) -> bool {
    let mut characters = text.chars();
    let is_a_digit = characters
        .next()
        .is_some_and(|digit| digit.is_ascii_digit() || RAISED_DIGITS.contains(&digit));
    is_a_digit && characters.next().is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: usize = usize::MAX;

    fn first(
        suggested: &str,
        os: Os,
    ) -> String {
        DownloadName::of(suggested, os).first(ROOM).unwrap()
    }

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
            (
                "a\u{61c}b\u{200b}c\u{feff}d\u{2028}e\u{2029}.txt",
                "a_b_c_d_e_.txt",
            ),
            ("a\nb\0.txt", "a_b_.txt"),
            ("report.pdf. . ", "report.pdf"),
            ("nul", "_nul"),
            ("Com1.txt", "_Com1.txt"),
            ("com\u{b9}.txt", "_com\u{b9}.txt"),
            ("LPT\u{b3}", "_LPT\u{b3}"),
            ("conin$.txt", "_conin$.txt"),
            ("CONOUT$", "_CONOUT$"),
            ("con.tar.gz", "_con.tar.gz"),
            ("console.txt", "console.txt"),
            ("com10.txt", "com10.txt"),
            ("", "download"),
            ("..", "download"),
        ] {
            assert_eq!(first(suggested, Os::Linux), wanted, "{suggested:?}");
        }
    }

    #[test]
    fn what_windows_follows_by_itself_gets_an_ending_it_does_not() {
        for (suggested, wanted) in [
            ("a.lnk", "a.download"),
            ("a.URL", "a.download"),
            ("a.scf. ", "a.download"),
            ("app.exe.local", "app.exe.download"),
            ("a.library-ms", "a.download"),
            ("a.lnk.txt", "a.lnk.txt"),
            ("url", "url"),
        ] {
            assert_eq!(first(suggested, Os::Windows), wanted, "{suggested:?}");
        }
        assert_eq!(first("a.local", Os::Linux), "a.local");
        assert_eq!(first("a.url", Os::MacOs), "a.url");
    }

    #[test]
    fn a_long_name_is_cut_before_its_ending_and_never_inside_a_letter() {
        let long = format!("{}.json", "ñ".repeat(MOST_BYTES));
        let wanted = format!("{}.json", "ñ".repeat(MOST_BYTES / 2));
        assert_eq!(first(&long, Os::Linux), wanted);
        let odd = format!("a{long}");
        let wanted = format!("a{}.json", "ñ".repeat(MOST_BYTES / 2 - 1));
        assert_eq!(first(&odd, Os::Linux), wanted);
    }

    #[test]
    fn a_number_goes_before_the_ending() {
        let name = |suggested| DownloadName::of(suggested, Os::Linux);
        assert_eq!(name("a.txt").numbered(2, ROOM).unwrap(), "a (2).txt");
        assert_eq!(name("a").numbered(1, ROOM).unwrap(), "a (1)");
    }

    #[test]
    fn a_name_gives_up_its_own_letters_first_and_does_not_fit_without_any() {
        let name = DownloadName::of("a\u{1f600}b cd.txt", Os::Windows);
        for (room, first, numbered) in [
            (11, Some("a\u{1f600}b cd.txt"), Some("a\u{1f600} (1).txt")),
            (9, Some("a\u{1f600}b.txt"), Some("a (1).txt")),
            (8, Some("a\u{1f600}b.txt"), None),
            (6, Some("a.txt"), None),
            (4, None, None),
        ] {
            assert_eq!(name.first(room).as_deref(), first, "{room}");
            assert_eq!(name.numbered(1, room).as_deref(), numbered, "{room}");
        }
    }
}
