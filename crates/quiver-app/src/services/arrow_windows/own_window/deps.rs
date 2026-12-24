use std::rc::Rc;
use std::sync::Arc;

use gpui::Window;
use quiver_state::persistence::KeyValueStore;
use quiver_state::queries::mutations::{Mutations, Variables};

use crate::bridge::spawn_detached;
use crate::services::arrow_windows::{Arrival, ArrowWindows, EmbeddedPages, ParentHandle};
use crate::services::AppServices;
use crate::window::Backing;

pub type FindParent = Box<dyn FnOnce(&Window) -> Option<ParentHandle>>;

#[derive(Clone)]
pub struct OwnWindowsDeps {
    pub windows: ArrowWindows,
    pub pages: Option<Arc<EmbeddedPages>>,
    pub store: Arc<dyn KeyValueStore>,
    pub backing: Backing,
    pub expect_window: Rc<dyn Fn() -> FindParent>,
    pub wait_for_page_to_go: Rc<dyn Fn()>,
    pub stop_arrow: Rc<dyn Fn(&str)>,
}

impl OwnWindowsDeps {
    pub fn of(
        services: &Arc<AppServices>,
        backing: Backing,
    ) -> Self {
        let (stopping, waiting) = (services.clone(), services.clone());
        Self {
            windows: services.arrow_windows.clone(),
            pages: services.pages.clone(),
            store: services.key_value.clone(),
            backing,
            expect_window: Rc::new(|| {
                let arrival = Arrival::expected();
                Box::new(move |window| arrival.of(window))
            }),
            wait_for_page_to_go: Rc::new(move || {
                if let Some(pages) = &waiting.pages {
                    waiting.handle().block_on(pages.settled());
                }
            }),
            stop_arrow: Rc::new(move |arrow| stop(&stopping, arrow.to_owned())),
        }
    }
}

fn stop(
    services: &AppServices,
    arrow: String,
) {
    let mutations = Mutations::new(services.api.clone(), services.queries.clone());
    spawn_detached(services.handle(), async move {
        if let Err(error) = mutations.stop(&arrow, &Variables::new()).await {
            log::warn!("{arrow} did not stop when its window closed: {error}");
        }
    });
}
