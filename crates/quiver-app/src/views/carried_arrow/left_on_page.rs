use gpui::{App, Entity, Window};
use quiver_state::arrow_details::removal::Removal;
use quiver_state::sidebar::{ArrowNow, MenuCommand};

use super::{CarriedArrow, CarriedFrom};
use crate::model::AppModel;
use crate::views::menus::ArrowAsked;
use crate::views::starting::{remove_from, AskedFrom};

fn removal_of(command: &MenuCommand) -> Option<Removal> {
    match command {
        MenuCommand::Uninstall => Some(Removal::Uninstall),
        MenuCommand::RemoveFromLibrary => Some(Removal::RemoveFromLibrary),
        _ => None,
    }
}

impl CarriedArrow {
    pub fn leave_on_page(
        &self,
        app: &Entity<AppModel>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.came_from != CarriedFrom::Sidebar {
            return;
        }
        let asked = ArrowAsked::new(app, &self.host, &self.namespace);
        let (app, arrow) = (app.clone(), self.namespace.clone());
        let on_close = move |command: Option<MenuCommand>, window: &mut Window, cx: &mut App| {
            let Some(removal) = command.as_ref().and_then(removal_of) else {
                return;
            };
            let from = AskedFrom::page_of(app.read(cx));
            remove_from(&app, &arrow, removal, from, window, cx);
        };
        let lines = |now: &ArrowNow<'_>, _: &AppModel| now.dropped_on_page();
        asked.read_and_show(lines, on_close, window, cx).detach();
    }
}
