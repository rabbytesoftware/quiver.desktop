use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct SessionToken {
    pub(super) token: String,
}
