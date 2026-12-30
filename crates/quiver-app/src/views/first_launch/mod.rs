mod parts;
#[cfg(test)]
mod tests;

use gpui::prelude::*;
use gpui::{div, Context, Entity, Window};

pub use self::parts::library_slot::library_slot;

use crate::model::AppModel;
use crate::views::screen_probe;

const SCREEN: &str = "first-launch";

pub struct FirstLaunchView {
    app: Entity<AppModel>,
}

impl FirstLaunchView {
    pub fn new(app: Entity<AppModel>) -> Self {
        Self { app }
    }
}

impl Render for FirstLaunchView {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .debug_selector(|| SCREEN.into())
            .relative()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(parts::card::card(SCREEN, &self.app, cx))
            .child(screen_probe(SCREEN))
    }
}
