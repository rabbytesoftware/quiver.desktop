use gpui::Context;
use quiver_state::first_launch::quiver_art;
use quiver_state::theme::NamedArt;

use super::{AppModel, Route};

impl AppModel {
    pub fn name_art(
        &mut self,
        page: Route,
        art: NamedArt,
        cx: &mut Context<Self>,
    ) {
        self.keep_icon_of(&page, &art);
        let named = Some((page, art));
        if self.page_art == named {
            return;
        }
        self.page_art = named;
        let app = cx.entity_id();
        cx.defer(move |cx| cx.notify(app));
    }

    fn keep_icon_of(
        &mut self,
        page: &Route,
        art: &NamedArt,
    ) {
        let (NamedArt::Opened(art) | NamedArt::Shown(art)) = art else {
            return;
        };
        if let Some(icon) = art.icon.as_deref().filter(|_| page == self.route()) {
            self.history.keep_icon(icon);
        }
    }

    pub fn named_art(&self) -> Option<NamedArt> {
        let named = self.page_art.as_ref();
        if let Some((_, art)) = named.filter(|(page, _)| page == self.route()) {
            return Some(art.clone());
        }
        match self.route() {
            Route::Arrow { namespace } => {
                NamedArt::of_arrow(namespace, &self.services.arrows.entries())
            }
            Route::Collection { .. } => None,
            Route::FirstLaunch => Some(quiver_art()),
            _ => Some(NamedArt::Nothing),
        }
    }
}
