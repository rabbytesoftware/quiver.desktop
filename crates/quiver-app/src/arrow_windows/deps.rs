use std::rc::Rc;
use std::sync::Arc;

use gpui::{App, Entity, Window};
use quiver_platform::presence::Comeback;
use quiver_state::persistence::KeyValueStore;
use quiver_theme::gradient::Backing;
use quiver_ui::AlertNotice;

use super::hosting::{closed_by_person, not_saved, not_saved_line, not_saved_notice};
use crate::model::AppModel;
use crate::services::{Arrival, ArrowWindows, EmbeddedPages, ParentHandle};

pub type ArrowClosed = Rc<dyn Fn(&str, &mut App)>;
pub type NotSaved = Rc<dyn Fn(&str, &mut App)>;
pub type NotSavedLine = Rc<dyn Fn(Option<&str>, &App) -> String>;
pub type NotSavedNotice = Rc<dyn Fn(&str, &App) -> AlertNotice>;
pub type FindParent = Box<dyn FnOnce(&Window) -> Option<ParentHandle>>;

#[derive(Clone)]
pub struct OwnWindowsDeps {
    pub windows: ArrowWindows,
    pub pages: Option<Arc<EmbeddedPages>>,
    pub store: Arc<dyn KeyValueStore>,
    pub backing: Backing,
    pub on_comeback: Rc<dyn Fn(Comeback)>,
    pub expect_window: Rc<dyn Fn() -> FindParent>,
    pub wait_for_page_to_go: Rc<dyn Fn()>,
    pub not_saved: NotSaved,
    pub not_saved_line: NotSavedLine,
    pub not_saved_notice: NotSavedNotice,
    pub closed_by_person: ArrowClosed,
}

impl OwnWindowsDeps {
    pub fn of(
        app: &Entity<AppModel>,
        backing: Backing,
        cx: &App,
    ) -> Self {
        let services = &app.read(cx).services;
        let (closing, waiting) = (app.clone(), services.clone());
        let (telling, wording, noticing) = (app.clone(), app.clone(), app.clone());
        Self {
            windows: services.arrow_windows.clone(),
            pages: services.pages.clone(),
            store: services.key_value.clone(),
            backing,
            on_comeback: services.on_comeback(),
            expect_window: Rc::new(|| {
                let arrival = Arrival::expected();
                Box::new(move |window| arrival.of(window))
            }),
            wait_for_page_to_go: Rc::new(move || {
                if let Some(pages) = &waiting.pages {
                    waiting.handle().block_on(pages.settled());
                }
            }),
            not_saved: Rc::new(move |line, cx| not_saved(&telling, line, cx)),
            not_saved_line: Rc::new(move |file, cx| not_saved_line(&wording, file, cx)),
            not_saved_notice: Rc::new(move |line, cx| not_saved_notice(&noticing, line, cx)),
            closed_by_person: Rc::new(move |arrow, cx| closed_by_person(&closing, arrow, cx)),
        }
    }
}
