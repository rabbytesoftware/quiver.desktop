use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Channel {
    pub(super) name: String,
}
