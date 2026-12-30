use gpui::prelude::*;
use gpui::{div, App, Context, Div, Entity, MouseButton, Stateful, Window};
use quiver_state::first_launch::{self, CardPointer, InstallFrom};
use quiver_state::namespace::bare_namespace;
use quiver_state::sidebar::{ArrowMenu, MenuCommand};
use quiver_state::tile::CardButton;
use quiver_ui::{MenuPlace, TileAction};

use crate::model::{AppModel, Route};
use crate::views::carried_arrow::CarriedArrow;
use crate::views::{menus, tiles};

const WIDTH: f32 = 326.0;
const AROUND_THE_CARD: &str = "first-launch.card";

pub fn card(
    screen: &str,
    app: &Entity<AppModel>,
    cx: &App,
) -> Stateful<Div> {
    let model = app.read(cx);
    let host = model.services.host.id();
    let card = tiles::as_it_stands(first_launch::card(&model.translator), app, cx);
    let carried = CarriedArrow::new(
        &host,
        &card.namespace,
        card.name.clone(),
        tiles::icon_of(&card),
    );
    let (opens, page, asks) = (app.clone(), Route::arrow(card.opens.clone()), app.clone());
    let tile = tiles::face_of(screen, &card, WIDTH, app, cx)
        .actions([get(&card.namespace, app, cx)])
        .dragged(CarriedArrow::is_lifted(&host, &card.namespace, cx))
        .on_click(move |_, _, cx| opens.update(cx, |app, cx| app.navigate(page.clone(), cx)))
        .on_drag(carried, CarriedArrow::lift)
        .on_mouse_down(MouseButton::Right, move |_, window, cx| {
            open_menu(&asks, window, cx);
        });
    let pointed = app.clone();
    div()
        .id(AROUND_THE_CARD)
        .on_hover(move |is_over, _, cx| {
            let pointer = match is_over {
                true => CardPointer::OnCard,
                false => CardPointer::Away,
            };
            pointed.update(cx, |app, cx| app.point_at_card(pointer, cx));
        })
        .child(tile)
}

fn get(
    namespace: &str,
    app: &Entity<AppModel>,
    cx: &App,
) -> TileAction {
    let id = format!("tile.{}.start", bare_namespace(namespace));
    let label = app.read(cx).t(CardButton::Get.label());
    let app = app.clone();
    TileAction::new(id, label, move |_, _, cx| {
        app.update(cx, |app, cx| app.install_quiver(InstallFrom::Card, cx));
    })
}

fn picked(
    app: &mut AppModel,
    command: Option<MenuCommand>,
    cx: &mut Context<AppModel>,
) {
    let page = Route::arrow(first_launch::card(&app.translator).opens);
    match command {
        Some(MenuCommand::OpenPage) => app.navigate(page, cx),
        Some(MenuCommand::Act(_)) => app.install_quiver(InstallFrom::Menu, cx),
        _ => {}
    }
}

fn open_menu(
    app: &Entity<AppModel>,
    window: &mut Window,
    cx: &mut App,
) {
    let translator = app.read(cx).translator;
    let app = app.clone();
    let carry_out = move |command: Option<MenuCommand>, _: &mut Window, cx: &mut App| {
        app.update(cx, |app, cx| picked(app, command, cx));
    };
    let lines = ArrowMenu::of_first_launch();
    let place = MenuPlace::AtPointer;
    menus::show(place, &lines, &translator, carry_out, window, cx);
}
