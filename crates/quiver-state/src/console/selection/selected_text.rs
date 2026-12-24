use super::Selected;
use crate::console::{ConsoleEntry, EntryText};

pub fn selected_text(
    selected: &Selected,
    entries: &[ConsoleEntry],
    text_of: impl Fn(&ConsoleEntry) -> EntryText,
) -> String {
    let parts = entries.iter().map(|entry| {
        let text = text_of(entry).text();
        text[selected.within(entry.id, &text)].to_owned()
    });
    parts.collect::<Vec<_>>().join("\n")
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
        let place = |entry, at| TextPlace { entry, at };
        let selected = Selected::nothing_at(place(3, 2)).up_to(place(1, 3));
        let text_of =
            |entry: &ConsoleEntry| EntryText::of(entry, None, |_| 0, &Translator::default());
        assert_eq!(selected_text(&selected, &entries, text_of), "st\n\nla");
    }
}
