use gpui::prelude::*;
use gpui::{div, px, Context, Entity, TestAppContext, VisualTestContext, Window};
use quiver_state::arrow_details::RunState;
use quiver_state::core_api::Method;
use quiver_state::tile::BadgePolicy;

use super::*;
use crate::views::consent::CONSENT_MODAL;
use crate::views::showing::{click, point_at, show};
use crate::views::starting::testing::{core_app, wait_for, GAME, STOP_GAME};

const WIDTH: f32 = 300.0;

struct OneCard {
    app: Entity<AppModel>,
    card: TileInput,
}

impl Render for OneCard {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let card = tile("page", &self.card, WIDTH, &self.app, cx);
        div().p(px(50.0)).child(card)
    }
}

fn game(state: RunState) -> TileInput {
    TileInput {
        state: Some(state),
        policy: BadgePolicy::WithLibraryState,
        user_installed: true,
        can_start: true,
        ..TileInput::arrow(GAME, "Game")
    }
}

fn press_its_button(window: &mut VisualTestContext) {
    point_at(window, &format!("page.tile.{GAME}"));
    click(window, "tile.github.com/acme/game.start");
}

#[gpui::test]
async fn the_button_of_a_lost_arrow_stops_the_version_on_the_card(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx);
    let card = game(RunState::Detached);
    let (_, window) = show(cx, |_| OneCard { app, card });
    press_its_button(window);
    core.wait_call(Method::Post, STOP_GAME).await;
}

#[gpui::test]
async fn a_start_from_a_card_asks_for_consent_like_any_other(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx);
    let (shown, card) = (app.clone(), game(RunState::Ready));
    let (_, window) = show(cx, |_| OneCard { app: shown, card });
    press_its_button(window);
    wait_for(&app, window, |app| app.modals.is_open(CONSENT_MODAL)).await;
    let route = app.read_with(window, |app, _| app.route().clone());
    assert_eq!(route, Route::Home, "the button does not open the page too");
}

#[gpui::test]
fn a_card_opens_the_page_of_its_arrow(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx);
    let (shown, card) = (app.clone(), game(RunState::Ready));
    let (_, window) = show(cx, |_| OneCard { app: shown, card });
    click(window, &format!("page.tile.{GAME}"));
    let route = app.read_with(window, |app, _| app.route().clone());
    assert_eq!(route, Route::arrow("github.com/acme/game"));
}
