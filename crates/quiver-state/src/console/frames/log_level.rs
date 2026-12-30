use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub(super) fn read(raw: Option<&Value>) -> Self {
        let name = raw.and_then(Value::as_str).map(str::to_lowercase);
        match name.as_deref() {
            Some("debug" | "trace") => Self::Debug,
            Some("warn" | "warning") => Self::Warn,
            Some("error" | "fatal" | "panic") => Self::Error,
            _ => Self::Info,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_level_is_read_whatever_the_core_calls_it_and_an_unknown_one_is_info() {
        for (raw, wanted) in [
            (json!("TRACE"), LogLevel::Debug),
            (json!("debug"), LogLevel::Debug),
            (json!("Warning"), LogLevel::Warn),
            (json!("fatal"), LogLevel::Error),
            (json!("panic"), LogLevel::Error),
            (json!("error"), LogLevel::Error),
            (json!("nope"), LogLevel::Info),
            (json!(3), LogLevel::Info),
        ] {
            assert_eq!(LogLevel::read(Some(&raw)), wanted, "{raw}");
        }
        assert_eq!(LogLevel::read(None), LogLevel::Info);
    }

    #[test]
    fn a_level_s_name_reads_back_as_itself() {
        for level in [
            LogLevel::Debug,
            LogLevel::Info,
            LogLevel::Warn,
            LogLevel::Error,
        ] {
            assert_eq!(LogLevel::read(Some(&json!(level.name()))), level);
        }
    }
}
