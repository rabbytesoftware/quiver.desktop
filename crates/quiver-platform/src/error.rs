pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cannot hear when the computer wakes: {0}")]
    Waking(String),
    #[error("cannot hear how much motion is wanted: {0}")]
    Motion(String),
    #[error("cannot hear whether Windows draws its blur: {0}")]
    Glass(String),
    #[error("cannot keep a window unseen until its first picture: {0}")]
    Cloak(String),
    #[error("settings file {path}: {source}")]
    Io {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    #[error("settings file {path} is not valid JSON: {source}")]
    Json {
        path: std::path::PathBuf,
        source: serde_json::Error,
    },
    #[error("setting `{key}`: {source}")]
    Value {
        key: String,
        source: serde_json::Error,
    },
    #[error("secret store: {0}")]
    Secret(String),
    #[error("the time format of the system: {0}")]
    TimeFormat(String),
    #[error("the window's blur: {0}")]
    Blur(String),
    #[error("the keyboard focus: {0}")]
    KeyboardFocus(String),
    #[error("the X server: {0}")]
    XServer(String),
    #[error("a question of the system: {0}")]
    Question(String),
    #[error("the window's place: {0}")]
    WindowPlace(String),
    #[error("the window's menu: {0}")]
    WindowMenu(String),
    #[error("no home directory could be determined for this user")]
    NoHome,
}
