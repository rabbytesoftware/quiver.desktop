use serde::{Deserialize, Serialize};

use super::{Overridable, SignalKind, StepBase, StepInterface};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ArrowStepDefinition {
    Run {
        #[serde(flatten)]
        base: StepBase,
        command: Overridable<String>,
        elevated: Overridable<bool>,
        timeout: Overridable<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ui: Option<StepInterface>,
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
        from: Overridable<String>,
        to: Overridable<String>,
    },
    Portable {
        #[serde(flatten)]
        base: StepBase,
        from: Overridable<String>,
        to: Overridable<String>,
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
            | Self::Extract { base, .. }
            | Self::Portable { base, .. }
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

    pub fn has_interface(&self) -> bool {
        matches!(self, Self::Run { ui: Some(_), .. })
    }

    fn texts(&self) -> Vec<&String> {
        match self {
            Self::Run { command, ui, .. } => {
                let folder = ui.as_ref().and_then(|ui| ui.folder.as_ref());
                command.on_every_platform().chain(folder).collect()
            }
            Self::Fetch {
                url, to, checksum, ..
            } => [url, to, checksum]
                .into_iter()
                .flat_map(Overridable::on_every_platform)
                .collect(),
            Self::Extract { from, to, .. } | Self::Portable { from, to, .. } => [from, to]
                .into_iter()
                .flat_map(Overridable::on_every_platform)
                .collect(),
            _ => Vec::new(),
        }
    }

    pub fn names(
        &self,
        variable: &str,
    ) -> bool {
        let reference = format!("${{{variable}}}");
        self.texts().iter().any(|text| text.contains(&reference))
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
    fn a_step_names_what_any_platforms_text_of_it_says() {
        let port = "${PORT}";
        for (sent, expected) in [
            (
                json!({"type": "run", "command": {"default": "a", "windows/amd64": port}}),
                true,
            ),
            (
                json!({"type": "run", "command": "a", "ui": {"static": port}}),
                true,
            ),
            (json!({"type": "run", "command": "$PORT ${PORTS}"}), false),
            (
                json!({"type": "run", "command": "a", "timeout": port}),
                false,
            ),
            (json!({"type": "fetch", "checksum": port}), true),
            (json!({"type": "extract", "from": port}), true),
            (json!({"type": "portable", "to": port}), true),
            (json!({"type": "signal", "signal": "kill"}), false),
        ] {
            let mut whole = json!({
                "title": "", "elevated": false, "timeout": "", "url": "", "to": "",
                "from": "", "checksum": "", "command": ""
            });
            let fields = whole.as_object_mut().unwrap();
            fields.extend(sent.as_object().unwrap().clone());
            let step: ArrowStepDefinition = serde_json::from_value(whole).unwrap();
            assert_eq!(step.names("PORT"), expected, "{sent}");
        }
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
