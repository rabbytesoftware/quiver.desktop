#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

pub fn normalise_level(raw: &str) -> Level {
    match raw {
        "debug" | "trace" => Level::Debug,
        "info" => Level::Info,
        "warn" | "warning" => Level::Warn,
        "error" | "fatal" | "panic" => Level::Error,
        _ => Level::Info,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_levels_are_untouched() {
        for level in [Level::Debug, Level::Info, Level::Warn, Level::Error] {
            assert_eq!(normalise_level(level.as_str()), level);
        }
    }

    #[test]
    fn aliases_map_onto_the_closest_level() {
        assert_eq!(normalise_level("trace"), Level::Debug);
        assert_eq!(normalise_level("warning"), Level::Warn);
        assert_eq!(normalise_level("fatal"), Level::Error);
        assert_eq!(normalise_level("panic"), Level::Error);
    }

    #[test]
    fn anything_else_is_info_rather_than_an_error() {
        assert_eq!(normalise_level("silent"), Level::Info);
        assert_eq!(normalise_level(""), Level::Info);
    }
}
