mod search_session;
#[cfg(test)]
pub mod testing;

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
    let session = Arc::new(SearchSession::new(&model.services, model.handle().clone()));
    cx.set_global(GlobalSearch(session.clone()));
    session
}
