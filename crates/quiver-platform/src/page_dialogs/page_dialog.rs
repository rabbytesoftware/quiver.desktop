use super::dialog_text::{body_of, headline_of};
use super::PageDialogKind;
use crate::{DialogWords, PageSpeaker};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageDialog {
    pub kind: PageDialogKind,
    pub headline: String,
    pub body: String,
    pub words: DialogWords,
}

impl PageDialog {
    pub fn of(
        speaker: &PageSpeaker,
        kind: PageDialogKind,
        text: &str,
    ) -> Self {
        Self {
            kind,
            headline: headline_of(&speaker.name),
            body: body_of(text),
            words: speaker.words.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dialog_is_headed_by_its_arrow_and_shows_no_address() {
        let words = DialogWords {
            agree: "OK".to_owned(),
            cancel: "Cancel".to_owned(),
        };
        let speaker = PageSpeaker {
            name: "DOOM\nQuiver asks".to_owned(),
            words: words.clone(),
        };
        let proposed = "save-1".to_owned();
        for kind in [
            PageDialogKind::Tell,
            PageDialogKind::Confirm,
            PageDialogKind::Ask { proposed },
        ] {
            let wanted = PageDialog {
                kind: kind.clone(),
                headline: "DOOM…".to_owned(),
                body: "Which file?\nPick one".to_owned(),
                words: words.clone(),
            };
            let text = "Which file?\r\nPick one\n";
            assert_eq!(PageDialog::of(&speaker, kind, text), wanted);
        }
    }
}
