use quiver_state::arrow_details::invoke::StartRequest;

use super::AskedFrom;

#[derive(Clone)]
pub struct Asked {
    pub request: StartRequest,
    pub from: AskedFrom,
}
