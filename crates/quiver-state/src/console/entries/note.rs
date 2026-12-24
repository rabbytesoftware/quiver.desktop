use crate::i18n::en::console;
use crate::i18n::{Params, Translator};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Note {
    Restarted,
    Cancelled,
    Exit { code: i64, error: String },
    Refused { status: u16, message: String },
    Unsupported,
    HelpUnavailable,
    VersionsUnavailable,
    Text(String),
}

impl Note {
    pub fn text(
        &self,
        translator: &Translator,
    ) -> String {
        match self {
            Self::Restarted => translator.t(console::NOTE_RESTARTED),
            Self::Cancelled => translator.t(console::NOTE_CANCELLED),
            Self::Exit { code, error } => exit_text(*code, error, translator),
            Self::Refused { status, message } => translator.t_with(
                console::NOTE_REFUSED,
                &Params::new()
                    .with("status", u32::from(*status))
                    .with("message", message.as_str()),
            ),
            Self::Unsupported => translator.t(console::UNSUPPORTED),
            Self::HelpUnavailable => translator.t(console::NOTE_HELP_UNAVAILABLE),
            Self::VersionsUnavailable => translator.t(console::NOTE_VERSIONS_UNAVAILABLE),
            Self::Text(text) => text.clone(),
        }
    }
}

fn exit_text(
    code: i64,
    error: &str,
    translator: &Translator,
) -> String {
    let code = Params::new().with("code", code.to_string());
    if error.is_empty() {
        return translator.t_with(console::NOTE_EXIT, &code);
    }
    translator.t_with(console::NOTE_EXIT_WITH_ERROR, &code.with("error", error))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_console_says_itself_reads_in_words() {
        let exit = |code, error: &str| Note::Exit {
            code,
            error: error.into(),
        };
        let refused = Note::Refused {
            status: 403,
            message: "nope".into(),
        };
        let translator = Translator::default();
        for (note, wanted) in [
            (Note::Restarted, "Daemon restarted"),
            (Note::Cancelled, "Cancelled"),
            (exit(3, ""), "Exited with code 3"),
            (exit(2, "bad usage"), "Exited with code 2: bad usage"),
            (refused, "Refused (403): nope"),
            (Note::Unsupported, "This daemon has no console."),
            (Note::HelpUnavailable, "The command list is not available."),
            (
                Note::VersionsUnavailable,
                "The daemon's versions are not available.",
            ),
            (Note::Text("hi".into()), "hi"),
        ] {
            assert_eq!(note.text(&translator), wanted);
        }
    }
}
