use crate::domain::{ArrowStepDefinition, SignalKind};
use crate::i18n::en::arrow_page::steps;
use crate::i18n::{Params, Translator};

const SCHEME_END: &str = "://";
const PATH: char = '/';

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepFact {
    Command(String),
    Download {
        file: String,
        source: String,
        is_checked: bool,
    },
    Signal(SignalKind),
}

fn is_written(text: &&str) -> bool {
    !text.trim().is_empty()
}

fn download(
    url: &str,
    is_checked: bool,
) -> Option<StepFact> {
    let address = url.split_once(SCHEME_END).map_or(url, |(_, rest)| rest);
    let path = address.split(['?', '#']).next().unwrap_or(address);
    let (source, below) = path.split_once(PATH).unwrap_or((path, ""));
    let file = below.rsplit(PATH).next().filter(is_written)?;
    Some(StepFact::Download {
        file: file.into(),
        source: source.into(),
        is_checked,
    })
}

impl StepFact {
    pub fn of(
        step: &ArrowStepDefinition,
        platform: &str,
    ) -> Option<Self> {
        match step {
            ArrowStepDefinition::Run { command, .. } => {
                let command = command.on(platform).map(String::as_str);
                let command = command.filter(is_written)?;
                Some(Self::Command(command.into()))
            }
            ArrowStepDefinition::Fetch { url, checksum, .. } => {
                let is_checked = checksum.on(platform).is_some_and(|sum| !sum.is_empty());
                download(url.on(platform)?, is_checked)
            }
            ArrowStepDefinition::Signal { signal, .. } => {
                signal.on(platform).copied().map(Self::Signal)
            }
            _ => None,
        }
    }

    pub fn read(
        &self,
        tr: &Translator,
    ) -> String {
        match self {
            Self::Command(command) => command.clone(),
            Self::Download {
                file,
                source,
                is_checked,
            } => {
                let key = match is_checked {
                    true => steps::FROM_CHECKED,
                    false => steps::FROM,
                };
                let params = Params::new()
                    .with("file", file.as_str())
                    .with("source", source.as_str());
                tr.t_with(key, &params)
            }
            Self::Signal(kind) => tr.t_with(
                steps::ASKS_TO_STOP,
                &Params::new().with("kind", kind.name()),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_step_says_the_one_thing_it_does() {
        let fetch = |url: &str, checksum: &str| json!({"type": "fetch", "title": "", "url": url, "to": "", "checksum": checksum, "timeout": ""});
        let zip = "https://example.com/releases/v2/game.zip?raw=1";
        for (sent, expected) in [
            (
                json!({"type": "run", "title": "", "elevated": true, "timeout": "",
                    "command": {"default": "a", "linux/amd64": "b"}}),
                Some("b"),
            ),
            (fetch(zip, ""), Some("game.zip from example.com")),
            (
                fetch(zip, "sha256:1"),
                Some("game.zip from example.com, checksum verified"),
            ),
            (
                json!({"type": "signal", "title": "", "signal": "graceful", "timeout": ""}),
                Some("Asks it to stop (graceful)"),
            ),
            (
                json!({"type": "extract", "title": "", "from": "", "to": ""}),
                None,
            ),
            (
                json!({"type": "run", "title": "", "elevated": false, "timeout": "", "command": " "}),
                None,
            ),
            (fetch("", ""), None),
            (fetch("https://example.com", ""), None),
            (
                fetch("https://example.com/releases/?raw=1", "sha256:1"),
                None,
            ),
        ] {
            let step: ArrowStepDefinition = serde_json::from_value(sent.clone()).unwrap();
            let fact = StepFact::of(&step, "linux/amd64");
            let read = fact.map(|fact| fact.read(&Translator::default()));
            assert_eq!(read.as_deref(), expected, "{sent}");
        }
    }
}
