use gpui::{App, Entity};
use quiver_state::tile::{CardButton, TileInput, TileModel};
use quiver_ui::{IconName, TileAction};

use crate::model::{AppModel, Route};
use crate::views::starting;

pub(super) fn button(
    model: &TileModel,
    card: &TileInput,
    page: &str,
    app: &Entity<AppModel>,
    cx: &App,
) -> Option<TileAction> {
    let button = model.button?;
    let label = app.read(cx).t(button.label());
    let (acts_on, page, app) = (model.namespace.clone(), page.to_owned(), app.clone());
    let id = format!("tile.{page}.start");
    let action = TileAction::new(id, label, move |_, _, cx| {
        press(button, &acts_on, &page, &app, cx);
    });
    let is_on_app_page = card.page_of.is_some();
    match icon(button).filter(|_| is_on_app_page) {
        Some(icon) => Some(action.icon(icon)),
        None => Some(action),
    }
}

fn icon(button: CardButton) -> Option<IconName> {
    match button {
        CardButton::Install => Some(IconName::ArrowLineDown),
        CardButton::Update => Some(IconName::ArrowClockwise),
        CardButton::Get | CardButton::Start | CardButton::Stop | CardButton::Open => None,
    }
}

fn press(
    button: CardButton,
    namespace: &str,
    page: &str,
    app: &Entity<AppModel>,
    cx: &mut App,
) {
    match button.action() {
        Some(kind) => starting::run(app, namespace, kind, cx),
        None => app.update(cx, |model, cx| model.navigate(Route::arrow(page), cx)),
    }
}
