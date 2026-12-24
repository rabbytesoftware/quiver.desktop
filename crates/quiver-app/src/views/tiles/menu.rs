use gpui::{App, Entity, Window};
use quiver_state::sidebar::{ArrowNow, MenuCommand};
use quiver_state::tile::TileInput;
use quiver_ui::MenuPlace;

use crate::model::{AppModel, OpenedCard};
use crate::views::menus::ArrowAsked;

pub(super) fn open(
    card: &TileInput,
    opened: &OpenedCard,
    app: &Entity<AppModel>,
    place: MenuPlace,
    window: &mut Window,
    cx: &mut App,
) {
    let host = app.read(cx).services.host.id();
    let asked = ArrowAsked::new(app, &host, &card.target()).at(place);
    let (app, opened) = (app.clone(), opened.clone());
    let on_close = move |command: Option<MenuCommand>, _: &mut Window, cx: &mut App| {
        if command == Some(MenuCommand::OpenPage) {
            app.update(cx, |model, cx| model.open_card(opened, cx));
        }
    };
    if !card.user_installed {
        let lines = |now: &ArrowNow<'_>, _: &AppModel| card.menu(now);
        return asked.show(None, lines, on_close, window, cx);
    }
    let card = card.clone();
    let lines = move |now: &ArrowNow<'_>, _: &AppModel| card.menu(now);
    asked.read_and_show(lines, on_close, window, cx).detach();
}
