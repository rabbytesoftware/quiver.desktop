use gpui::{App, Entity};
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::namespace::bare_namespace;
use quiver_state::tile::{CardButton, TileInput, TileModel};
use quiver_ui::{IconName, TileAction};

use crate::model::AppModel;
use crate::views::starting;

pub(super) fn button(
    model: &TileModel,
    card: &TileInput,
    app: &Entity<AppModel>,
    cx: &App,
) -> Option<TileAction> {
    let button = model.button?;
    let label = app.read(cx).t(button.label());
    let (acts_on, name, app) = (model.target.clone(), card.name.clone(), app.clone());
    let id = format!("tile.{}.start", bare_namespace(&card.namespace));
    let action = TileAction::new(id, label, move |_, _, cx| match button.action() {
        Some(action) => {
            let host = app.read(cx).services.host.id();
            let request = StartRequest::new(&host, &acts_on, action).named(&name);
            starting::start(&app, request, cx);
        }
        None => app.update(cx, |model, cx| model.open_own_window(&acts_on, cx)),
    });
    let action = action.disabled(model.is_unfit);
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
