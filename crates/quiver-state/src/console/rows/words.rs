use super::{PartTone, RowPart};

const HOST: &str = "github.com/";
const SPACE: char = ' ';

pub(super) fn parts_of(text: &str) -> Vec<RowPart> {
    let mut parts = Vec::new();
    for word in text.split_inclusive(SPACE) {
        match setting(word).or_else(|| arrow(word)) {
            Some(told_apart) => parts.extend(told_apart),
            None => add_plain(&mut parts, word),
        }
    }
    parts
}

fn add_plain(
    parts: &mut Vec<RowPart>,
    word: &str,
) {
    match parts.last_mut() {
        Some(last) if last.tone == PartTone::Plain => last.text.push_str(word),
        _ => parts.push(RowPart::new(word, PartTone::Plain)),
    }
}

fn setting(word: &str) -> Option<[RowPart; 2]> {
    let (key, value) = word.split_once('=')?;
    let is_name = |letter: char| letter.is_ascii_lowercase() || letter == '_';
    if key.is_empty() || !key.chars().all(is_name) {
        return None;
    }
    Some([
        RowPart::new(format!("{key}="), PartTone::Quiet),
        RowPart::new(value, PartTone::Value),
    ])
}

fn arrow(word: &str) -> Option<[RowPart; 2]> {
    let path = word.strip_prefix(HOST)?;
    let slashes: Vec<usize> = path.match_indices('/').map(|(at, _)| at).collect();
    let owner_ends = slashes.get(1).or(slashes.first())?;
    let (owner, name) = word.split_at(HOST.len() + owner_ends + 1);
    if name.trim_end().is_empty() {
        return None;
    }
    Some([
        RowPart::new(owner, PartTone::Quiet),
        RowPart::new(name, PartTone::Arrow),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_tells_its_settings_and_its_arrows_apart_and_loses_no_letter() {
        use PartTone::{Arrow, Plain, Quiet, Value};
        for (text, wanted) in [
            ("arrows loaded", vec![("arrows loaded", Plain)]),
            (
                "loaded count=14 now",
                vec![
                    ("loaded ", Plain),
                    ("count=", Quiet),
                    ("14 ", Value),
                    ("now", Plain),
                ],
            ),
            (
                "run github.com/owner/repo/doom method=start",
                vec![
                    ("run ", Plain),
                    ("github.com/owner/repo/", Quiet),
                    ("doom ", Arrow),
                    ("method=", Quiet),
                    ("start", Value),
                ],
            ),
            (
                "github.com/owner/repo   running",
                vec![
                    ("github.com/owner/", Quiet),
                    ("repo ", Arrow),
                    ("  running", Plain),
                ],
            ),
            ("github.com/owner", vec![("github.com/owner", Plain)]),
            ("github.com/owner/ ", vec![("github.com/owner/ ", Plain)]),
            ("A=1 =2", vec![("A=1 =2", Plain)]),
            ("", vec![]),
        ] {
            let parts: Vec<RowPart> = wanted
                .into_iter()
                .map(|(part, tone)| RowPart::new(part, tone))
                .collect();
            assert_eq!(parts_of(text), parts, "{text}");
        }
    }
}
