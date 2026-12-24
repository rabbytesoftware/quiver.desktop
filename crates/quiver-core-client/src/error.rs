const NO_POSITION: usize = 0;

#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
    #[error("connect failed: {0}")]
    Connect(String),
    #[error("connect failed: {0}")]
    Busy(String),
    #[error("protocol error: {0}")]
    Protocol(String),
    #[error("{0}")]
    Health(String),
    #[error("{0}")]
    Pairing(String),
    #[error("connect failed: {reason}")]
    Tls {
        host: String,
        port: u16,
        reason: String,
    },
    #[error("the Core redirects to https")]
    Moved,
    #[error("the page redirects to https, where no Core answers")]
    PageMoved,
    #[error("the Core redirects to https, where none answers: {reason}")]
    OnlyOverHttps { host: String, reason: Box<Error> },
    #[error("the certificate isn't valid")]
    Certificate { host: String },
    #[error("cannot remove local connection")]
    CannotRemoveLocal,
    #[error("cannot rename local connection")]
    CannotRenameLocal,
    #[error("connection {0} not found")]
    ConnectionNotFound(String),
    #[error("another switch came after this one")]
    Superseded,
    #[error("{0}")]
    Settings(String),
    #[error("{0}")]
    Secret(String),
    #[error("{0}")]
    Daemon(String),
    #[error("ws connection {0} is closed")]
    WsClosed(String),
    #[error("no open ws connection {0}")]
    NoSuchWs(String),
    #[error("open ws {path}: {source}")]
    OpenWs { path: String, source: Box<Error> },
    #[error("command is longer than {0} bytes")]
    LineTooLong(usize),
    #[error("{message} (status {status})")]
    Api {
        status: u16,
        message: String,
        code: Option<String>,
        detail: Option<Box<serde_json::Value>>,
    },
}

impl Error {
    pub fn without_what_core_said(&self) -> String {
        match self {
            Self::Api { status, .. } => answered(*status),
            Self::OpenWs { path, source } => {
                format!("open ws {path}: {}", source.without_what_core_said())
            }
            told_by_quiver => told_by_quiver.to_string(),
        }
    }
}

pub fn answered(status: u16) -> String {
    format!("quiver.core answered {status}")
}

pub fn malformed(error: &serde_json::Error) -> String {
    let (kind, line, column) = (error.classify(), error.line(), error.column());
    match line {
        NO_POSITION => format!("{kind:?}"),
        _ => format!("{kind:?} at line {line}, column {column}"),
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    fn refused() -> Error {
        Error::Api {
            status: 422,
            message: "hunter2".into(),
            code: None,
            detail: None,
        }
    }

    #[test]
    fn a_line_of_the_log_repeats_nothing_core_said() {
        let opening = Error::OpenWs {
            path: "/v0/runtime".into(),
            source: Box::new(refused()),
        };
        for (error, line) in [
            (refused(), "quiver.core answered 422"),
            (opening, "open ws /v0/runtime: quiver.core answered 422"),
            (Error::Connect("refused".into()), "connect failed: refused"),
        ] {
            assert_eq!(error.without_what_core_said(), line);
        }
    }

    #[test]
    fn a_malformed_answer_is_placed_and_not_quoted() {
        let wrong = serde_json::from_str::<u8>(r#""hunter2""#).unwrap_err();
        assert_eq!(malformed(&wrong), "Data at line 1, column 9");
        let wrong = serde_json::from_value::<u8>("hunter2".into()).unwrap_err();
        assert_eq!(malformed(&wrong), "Data");
    }
}
