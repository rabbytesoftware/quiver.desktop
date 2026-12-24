use std::rc::Rc;
use std::sync::Arc;

use gpui::{App, Entity, Window};
use quiver_platform::presence::Comeback;
use quiver_state::persistence::KeyValueStore;
use quiver_theme::gradient::Backing;
use quiver_ui::AlertNotice;

use super::hosting::{closed_by_person, not_saved, not_saved_line, not_saved_notice};
use crate::model::AppModel;
use crate::services::{ArrowWindows, EmbeddedPages, PagesGone, ParentHandle};

pub type ArrowClosed = Rc<dyn Fn(&str, &mut App)>;
pub type NotSaved = Rc<dyn Fn(&str, &mut App)>;
pub type NotSavedLine = Rc<dyn Fn(Option<&str>, &App) -> String>;
pub type NotSavedNotice = Rc<dyn Fn(&str, &App) -> AlertNotice>;
pub type FindParent = Rc<dyn Fn(&Window, &App) -> Option<ParentHandle>>;

#[derive(Clone)]
pub struct OwnWindowsDeps {
    pub windows: ArrowWindows,
    pub pages: Option<Arc<EmbeddedPages>>,
    pub store: Arc<dyn KeyValueStore>,
    pub backing: Backing,
    pub on_comeback: Rc<dyn Fn(Comeback)>,
    pub find_parent: FindParent,
    pub page_gone: Rc<dyn Fn() -> Option<PagesGone>>,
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
        let (closing, leaving) = (app.clone(), services.pages.clone());
        let (telling, wording, noticing) = (app.clone(), app.clone(), app.clone());
        Self {
            windows: services.arrow_windows.clone(),
            pages: services.pages.clone(),
            store: services.key_value.clone(),
            backing,
            on_comeback: services.on_comeback(),
            find_parent: Rc::new(ParentHandle::of),
            page_gone: Rc::new(move || leaving.as_ref()?.all_gone()),
            not_saved: Rc::new(move |line, cx| not_saved(&telling, line, cx)),
            not_saved_line: Rc::new(move |file, cx| not_saved_line(&wording, file, cx)),
            not_saved_notice: Rc::new(move |line, cx| not_saved_notice(&noticing, line, cx)),
            closed_by_person: Rc::new(move |arrow, cx| closed_by_person(&closing, arrow, cx)),
        }
    }
}
