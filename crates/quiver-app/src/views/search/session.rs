mod native_platform;
mod search_session;

use std::sync::Arc;

use gpui::{App, Global};

use crate::model::app_model;

pub use search_session::SearchSession;

struct GlobalSearch(Arc<SearchSession>);

impl Global for GlobalSearch {}

pub fn session(cx: &mut App) -> Arc<SearchSession> {
    if let Some(global) = cx.try_global::<GlobalSearch>() {
        return global.0.clone();
    }
    let model = app_model(cx).read(cx);
    let (api, handle) = (model.services.api.clone(), model.handle().clone());
    let session = Arc::new(SearchSession::new(api, handle));
    cx.set_global(GlobalSearch(session.clone()));
    session
}
