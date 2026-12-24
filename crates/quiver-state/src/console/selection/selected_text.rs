use super::Selected;
use crate::console::{ConsoleEntry, EntryText};

const LINE_END: &str = "\n";

pub fn selected_text(
    selected: &Selected,
    entries: &[ConsoleEntry],
    text_of: impl Fn(&ConsoleEntry) -> EntryText,
    line_end: &str,
) -> String {
    let parts = entries.iter().map(|entry| {
        let text = text_of(entry).text();
        text[selected.within(entry.id, &text)].to_owned()
    });
    let text = parts.collect::<Vec<_>>().join(LINE_END);
    text.replace(LINE_END, line_end)
}

#[cfg(test)]
mod tests {
    use super::super::TextPlace;
    use super::*;
    use crate::console::{NewEntry, Stream};
    use crate::i18n::Translator;

    #[test]
    fn what_is_copied_has_a_line_for_each_line() {
        let out = |id, text: &str| ConsoleEntry {
            id,
            body: NewEntry::Out {
                stream: Stream::Stdout,
                text: text.into(),
            },
        };
        let entries = [out(1, "first"), out(2, ""), out(3, "last")];
        let place = |entry, at| Selected::nothing_at(TextPlace { entry, at });
        let selected = place(3, 2).reaching(place(1, 3));
        for (line_end, wanted) in [("\n", "st\n\nla"), ("\r\n", "st\r\n\r\nla")] {
            let text_of =
                |entry: &ConsoleEntry| EntryText::of(entry, None, |_| 0, &Translator::default());
            let copied = selected_text(&selected, &entries, text_of, line_end);
            assert_eq!(copied, wanted);
        }
    }
}
