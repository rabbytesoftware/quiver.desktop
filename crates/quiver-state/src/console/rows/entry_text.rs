use std::ops::Range;

use super::{ConsoleRow, PartTone, RowPart};
use crate::console::entries::{ConsoleEntry, NewEntry};
use crate::console::frames::{json_lines, JsonLine, LogRecord};
use crate::console::selection::Selected;
use crate::i18n::Translator;

const LINE_END: char = '\n';
const INDENT: &str = "  ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryText {
    pub row: ConsoleRow,
    pub details: Vec<Vec<RowPart>>,
}

impl EntryText {
    pub fn of(
        entry: &ConsoleEntry,
        opened: Option<u64>,
        offset_ms: fn(i64) -> i64,
        translator: &Translator,
    ) -> Self {
        let details = match &entry.body {
            NewEntry::Log(record) if opened == Some(entry.id) => json_of(record),
            _ => Vec::new(),
        };
        Self {
            row: ConsoleRow::of(&entry.body, offset_ms, translator),
            details,
        }
    }

    pub fn text(&self) -> String {
        self.laid_out().0
    }

    fn laid_out(&self) -> (String, Vec<Range<usize>>) {
        let (mut text, mut pieces) = self.row.laid_out();
        for line in &self.details {
            text.push(LINE_END);
            let starts = text.len();
            text.extend(line.iter().map(|part| part.text.as_str()));
            pieces.push(starts..text.len());
        }
        (text, pieces)
    }

    pub(in crate::console) fn shows(
        &self,
        selected: &Selected,
        entry: u64,
    ) -> bool {
        let text = self.text();
        let selected = selected.within(entry, &text);
        let mut pieces = self.within_pieces(&selected).into_iter();
        text[selected].contains(LINE_END) || pieces.any(|piece| !piece.is_empty())
    }

    pub fn place_of(
        &self,
        piece: usize,
        letter: usize,
    ) -> Option<usize> {
        let piece = self.laid_out().1.get(piece)?.clone();
        Some(piece.start.saturating_add(letter).min(piece.end))
    }

    pub fn within_pieces(
        &self,
        selected: &Range<usize>,
    ) -> Vec<Range<usize>> {
        let part = |piece: Range<usize>| {
            let starts = selected.start.clamp(piece.start, piece.end);
            let ends = selected.end.clamp(piece.start, piece.end);
            starts - piece.start..ends - piece.start
        };
        self.laid_out().1.into_iter().map(part).collect()
    }
}

fn json_of(record: &LogRecord) -> Vec<Vec<RowPart>> {
    let mut fields: Vec<_> = json_lines(record).into_iter().map(json_line).collect();
    let but_the_last = fields.len().saturating_sub(1);
    for field in &mut fields[..but_the_last] {
        field.push(RowPart::new(",", PartTone::Plain));
    }
    let mut lines = vec![vec![RowPart::new("{", PartTone::Plain)]];
    lines.extend(fields);
    lines.push(vec![RowPart::new("}", PartTone::Plain)]);
    lines
}

fn json_line(line: JsonLine) -> Vec<RowPart> {
    vec![
        RowPart::new(format!("{INDENT}\"{}\": ", line.key), PartTone::Quiet),
        RowPart::new(line.value, PartTone::Plain),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::frames::LogLevel;

    fn record() -> ConsoleEntry {
        ConsoleEntry {
            id: 3,
            body: NewEntry::Log(LogRecord {
                seq: 1,
                iso: "t".into(),
                level: LogLevel::Info,
                component: String::new(),
                msg: "hi".into(),
                fields: Vec::new(),
            }),
        }
    }

    fn text_of(
        entry: &ConsoleEntry,
        opened: Option<u64>,
    ) -> EntryText {
        EntryText::of(entry, opened, |_| 0, &Translator::default())
    }

    #[test]
    fn an_opened_record_has_its_json_under_its_line() {
        let entry = record();
        assert_eq!(text_of(&entry, Some(2)).text(), "t INFO hi");
        let wanted =
            "t INFO hi\n{\n  \"time\": \"t\",\n  \"level\": \"info\",\n  \"msg\": \"hi\"\n}";
        assert_eq!(text_of(&entry, Some(3)).text(), wanted);
    }

    #[test]
    fn every_piece_stands_where_the_text_has_it() {
        let opened = text_of(&record(), Some(3));
        let text = opened.text();
        let pieces: Vec<&str> = opened
            .laid_out()
            .1
            .into_iter()
            .map(|piece| &text[piece])
            .collect();
        let json = [
            "{",
            "  \"time\": \"t\",",
            "  \"level\": \"info\",",
            "  \"msg\": \"hi\"",
            "}",
        ];
        assert_eq!(pieces, [&["t", "INFO", "", "hi"][..], &json[..]].concat());
    }

    #[test]
    fn a_record_without_a_message_has_its_json_where_the_text_has_it() {
        let mut entry = record();
        if let NewEntry::Log(record) = &mut entry.body {
            record.msg.clear();
        }
        let opened = text_of(&entry, Some(3));
        let (text, pieces) = opened.laid_out();
        assert_eq!((&text[..6], &text[pieces[3].clone()]), ("t INFO", ""));
        assert_eq!(&text[pieces[4].clone()], "{");
        assert_eq!(&text[pieces[5].clone()], "  \"time\": \"t\",");
    }

    #[test]
    fn a_letter_of_a_piece_has_its_place_in_the_text_and_never_leaves_its_piece() {
        let opened = text_of(&record(), Some(3));
        let places = [(1, 2), (1, 9), (4, 1), (40, 0)];
        let found = places.map(|(piece, letter)| opened.place_of(piece, letter));
        assert_eq!(found, [Some(4), Some(6), Some(11), None]);
    }

    #[test]
    fn a_selection_is_cut_at_the_ends_of_every_piece() {
        let entry = ConsoleEntry {
            id: 1,
            body: NewEntry::Raw("odd".into()),
        };
        let (closed, plain) = (text_of(&record(), None), text_of(&entry, None));
        assert_eq!(closed.within_pieces(&(3..8)), [1..1, 1..4, 0..0, 0..1]);
        assert_eq!(plain.within_pieces(&(1..3)), [0..0, 0..0, 0..0, 1..3]);
    }
}
