use std::path::PathBuf;

pub(super) struct StartedDownload {
    pub from: String,
    pub to: PathBuf,
}
