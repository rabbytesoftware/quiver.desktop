use super::release_version::split_label;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuildChannel {
    Stable,
    Beta,
    Hotfix,
    Nightly,
    Dev,
}

impl BuildChannel {
    pub fn of(
        pipeline: &str,
        label: &str,
    ) -> Self {
        Self::of_pipeline(pipeline)
            .or_else(|| split_label(label).0)
            .unwrap_or(Self::Dev)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Beta => "beta",
            Self::Hotfix => "hotfix",
            Self::Nightly => "nightly",
            Self::Dev => "dev",
        }
    }

    fn of_pipeline(channel: &str) -> Option<Self> {
        match channel.trim().to_lowercase().as_str() {
            "stable" => Some(Self::Stable),
            "beta" => Some(Self::Beta),
            "hotfix" => Some(Self::Hotfix),
            "nightly" | "nightly-rolling" | "nightly-latest" => Some(Self::Nightly),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::BuildChannel::{self, Beta, Dev, Hotfix, Nightly, Stable};

    #[test]
    fn the_pipeline_names_the_channel_then_the_label_and_else_it_is_dev() {
        for (pipeline, label, expected) in [
            ("stable", "", Stable),
            (" Beta ", "", Beta),
            ("hotfix", "", Hotfix),
            ("nightly-rolling", "", Nightly),
            ("nightly-latest", "nightly-latest", Nightly),
            ("stable", "beta-26.5-4", Stable),
            ("", "hotfix-26.5-1", Hotfix),
            ("preview", "beta-26.5-4", Beta),
            ("", "0.1.0", Dev),
            ("", "nightly-latest", Dev),
            ("", "", Dev),
        ] {
            assert_eq!(
                BuildChannel::of(pipeline, label),
                expected,
                "{pipeline:?} {label:?}"
            );
        }
    }
}
