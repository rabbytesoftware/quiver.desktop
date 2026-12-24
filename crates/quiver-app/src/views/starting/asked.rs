use quiver_state::arrow_details::invoke::StartRequest;

use crate::model::Route;

#[derive(Clone)]
pub struct Asked {
    pub request: StartRequest,
    pub from: Route,
}
