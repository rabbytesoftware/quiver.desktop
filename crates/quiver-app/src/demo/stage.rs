#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    #[default]
    Filled,
    Loading,
    Failed,
    Disconnected,
    Empty,
}

impl Stage {
    pub fn from_environment() -> Self {
        let asked = std::env::var("QUIVER_DEMO_STAGE").unwrap_or_default();
        Self::named(&asked).unwrap_or_default()
    }

    fn named(name: &str) -> Option<Self> {
        match name {
            "filled" => Some(Self::Filled),
            "loading" => Some(Self::Loading),
            "failed" => Some(Self::Failed),
            "disconnected" => Some(Self::Disconnected),
            "empty" => Some(Self::Empty),
            _ => None,
        }
    }

    pub fn answer<T>(
        self,
        filled: T,
        empty: T,
    ) -> Option<T> {
        match self {
            Self::Filled => Some(filled),
            Self::Empty => Some(empty),
            Self::Loading | Self::Failed | Self::Disconnected => None,
        }
    }

    pub fn error(self) -> Option<String> {
        let has_failed = matches!(self, Self::Failed | Self::Disconnected);
        has_failed.then(|| "The demo answers with a failure.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stage_has_an_answer_or_a_failure_or_neither() {
        for (name, answer, has_failed) in [
            ("filled", Some(1), false),
            ("loading", None, false),
            ("failed", None, true),
            ("disconnected", None, true),
            ("empty", Some(0), false),
        ] {
            let stage = Stage::named(name).unwrap();
            assert_eq!(stage.answer(1, 0), answer, "{name}");
            assert_eq!(stage.error().is_some(), has_failed, "{name}");
        }
        assert_eq!(Stage::named("nope"), None);
    }
}
