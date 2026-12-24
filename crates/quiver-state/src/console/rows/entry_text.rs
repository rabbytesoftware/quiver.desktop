use std::ops::Range;

use super::{ConsoleRow, PartTone, RowPart};
use crate::console::entries::{ConsoleEntry, NewEntry};
use crate::console::frames::{json_lines, JsonLine, LogRecord};
use crate::i18n::Translator;

const BETWEEN_CELLS: usize = 1;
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
        let mut text = self.row.text();
        for line in &self.details {
            text.push('\n');
            text.extend(line.iter().map(|part| part.text.as_str()));
        }
        text
    }

    pub fn pieces(&self) -> Vec<Range<usize>> {
        let row = &self.row;
        let mut pieces = Vec::new();
        let mut at = 0;
        for cell in [row.time.len(), row.chip.len(), row.source.len()] {
            pieces.push(at..at + cell);
            at += match cell {
                0 => 0,
                _ => cell + BETWEEN_CELLS,
            };
        }
        let lines = std::iter::once(&row.parts).chain(&self.details);
        for line in lines {
            let length: usize = line.iter().map(|part| part.text.len()).sum();
            pieces.push(at..at + length);
            at += length + BETWEEN_CELLS;
        }
        pieces
    }

    pub fn place_of(
        &self,
        piece: usize,
        letter: usize,
    ) -> Option<usize> {
        let piece = self.pieces().get(piece)?.clone();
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
        self.pieces().into_iter().map(part).collect()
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
            .pieces()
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
