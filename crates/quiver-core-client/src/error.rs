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

pub type Result<T> = std::result::Result<T, Error>;
