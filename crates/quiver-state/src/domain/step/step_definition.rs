use serde::{Deserialize, Serialize};

use super::{Overridable, SignalKind, StepBase};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ArrowStepDefinition {
    Run {
        #[serde(flatten)]
        base: StepBase,
        command: Overridable<String>,
        elevated: Overridable<bool>,
        timeout: Overridable<String>,
    },
    Fetch {
        #[serde(flatten)]
        base: StepBase,
        url: Overridable<String>,
        to: Overridable<String>,
        checksum: Overridable<String>,
        timeout: Overridable<String>,
    },
    Signal {
        #[serde(flatten)]
        base: StepBase,
        signal: Overridable<SignalKind>,
        timeout: Overridable<String>,
    },
    Dependencies {
        #[serde(flatten)]
        base: StepBase,
    },
    Extract {
        #[serde(flatten)]
        base: StepBase,
    },
    Portable {
        #[serde(flatten)]
        base: StepBase,
    },
    Expose {
        #[serde(flatten)]
        base: StepBase,
    },
    Unexpose {
        #[serde(flatten)]
        base: StepBase,
    },
    #[serde(untagged)]
    Other {
        #[serde(flatten)]
        base: StepBase,
    },
}

impl ArrowStepDefinition {
    pub fn title(&self) -> &str {
        match self {
            Self::Run { base, .. }
            | Self::Fetch { base, .. }
            | Self::Signal { base, .. }
            | Self::Dependencies { base }
            | Self::Extract { base }
            | Self::Portable { base }
            | Self::Expose { base }
            | Self::Unexpose { base }
            | Self::Other { base } => &base.title,
        }
    }
}

impl ArrowStepDefinition {
    pub fn written(&self) -> Option<&str> {
        let text = match self {
            Self::Run { command, .. } => command,
            Self::Fetch { url, .. } => url,
            _ => return None,
        };
        text.written().map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn base(title: &str) -> StepBase {
        StepBase {
            title: title.into(),
            exit_on_failure: None,
        }
    }

    #[test]
    fn a_step_reads_and_writes_what_core_sends() {
        let sent = json!({
            "type": "run", "title": "go", "command": {"default": "a", "linux/amd64": "b"},
            "elevated": false, "timeout": "5s"
        });
        let step: ArrowStepDefinition = serde_json::from_value(sent.clone()).unwrap();
        assert!(matches!(
            &step,
            ArrowStepDefinition::Run { command: Overridable::PerPlatform(commands), .. }
                if commands.len() == 2
        ));
        assert_eq!(serde_json::to_value(&step).unwrap(), sent);
    }

    #[test]
    fn a_kind_of_step_this_app_does_not_know_keeps_its_title() {
        for (sent, expected) in [
            (
                json!({"type": "dependencies", "title": "Services"}),
                ArrowStepDefinition::Dependencies {
                    base: base("Services"),
                },
            ),
            (
                json!({"type": "mount", "title": "Mount it", "at": "/data"}),
                ArrowStepDefinition::Other {
                    base: base("Mount it"),
                },
            ),
        ] {
            let step: ArrowStepDefinition = serde_json::from_value(sent).unwrap();
            assert_eq!((step.title(), &step), (expected.title(), &expected));
        }
    }
}
