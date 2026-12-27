mod icon_host;
mod shown_cards;

use std::cell::Cell;
use std::rc::Rc;

use gpui::{Entity, TestAppContext, VisualTestContext};
use quiver_theme::art::ArtGround;
use quiver_theme::gradient::Backing;
use quiver_theme::{Color, Mode, Tokens};

use self::icon_host::IconHost;
use self::shown_cards::ShownCards;
use super::ArtReader;

const RED_HUE: f32 = 25.0;
const CARDS: usize = 3;
const BLUE: &str = "http://icons.example/1d63ed";
const BLACK: &str = "http://icons.example/000000";
const WHITE: &str = "http://icons.example/ffffff";
const MISSING: &str = "http://icons.example/missing";

fn reader(cx: &mut TestAppContext) -> Entity<ArtReader> {
    cx.update(|cx| {
        let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
        quiver_ui::install(cx, Mode::Light, Backing::Opaque, &tokens);
        ArtReader::install(cx)
    })
}

fn visit<'a>(
    icon: Option<&str>,
    cx: &'a mut TestAppContext,
) -> (Entity<ShownCards>, &'a mut VisualTestContext) {
    let icon = icon.map(Into::into);
    cx.add_window_view(|_, _| ShownCards {
        icon,
        banner: None,
        count: CARDS,
        draws: 0,
    })
}

fn ground(
    reader: &Entity<ArtReader>,
    icon: Option<&str>,
    cx: &VisualTestContext,
) -> ArtGround {
    reader.read_with(cx, |reader, _| reader.ground(RED_HUE, icon))
}

#[gpui::test]
async fn drawn_art_is_neutral_until_its_icon_is_read_and_then_has_its_colour(
    cx: &mut TestAppContext
) {
    let blue = ArtGround::OfIcon(Color::from_bytes([0x1d, 0x63, 0xed]));
    let black = ArtGround::OfIcon(Color::BLACK);
    let hash = ArtGround::OfHue(RED_HUE);
    let host = IconHost::install(cx);
    let reader = reader(cx);
    for (icon, before, after) in [
        (Some(BLUE), ArtGround::Neutral, blue),
        (Some(BLACK), ArtGround::Neutral, black),
        (Some(WHITE), ArtGround::Neutral, ArtGround::Neutral),
        (Some(MISSING), ArtGround::Neutral, hash),
        (None, hash, hash),
    ] {
        let door = host.shut();
        let (_, cx) = visit(icon, cx);
        assert_eq!(ground(&reader, icon, cx), before, "{icon:?}");
        drop(door);
        cx.run_until_parked();
        assert_eq!(ground(&reader, icon, cx), after, "{icon:?}");
    }
}

#[gpui::test]
async fn an_icon_is_read_once_for_every_card_draw_and_visit(cx: &mut TestAppContext) {
    let host = IconHost::install(cx);
    let reader = reader(cx);
    let readings = Rc::new(Cell::new(0));
    let ended = Rc::clone(&readings);
    cx.update(|cx| cx.observe(&reader, move |_, _| ended.set(ended.get() + 1)))
        .detach();
    for _ in 0..3 {
        let (cards, cx) = visit(Some(BLUE), cx);
        cx.run_until_parked();
        cards.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        cx.update(|window, _| window.remove_window());
    }
    assert_eq!((host.asked(), readings.get()), (1, 1));
}

#[gpui::test]
async fn a_card_is_drawn_again_when_an_icon_was_read(cx: &mut TestAppContext) {
    IconHost::install(cx);
    let reader = reader(cx);
    let (cards, cx) = visit(Some(BLUE), cx);
    cx.run_until_parked();
    let draws = |cx: &VisualTestContext| cards.read_with(cx, |cards, _| cards.draws);
    let settled = draws(cx);
    reader.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert_eq!(draws(cx), settled + 1);
}

#[gpui::test]
async fn the_icon_of_a_card_whose_banner_shows_is_not_read(cx: &mut TestAppContext) {
    let host = IconHost::install(cx);
    let reader = reader(cx);
    let (_, cx) = cx.add_window_view(|_, _| ShownCards {
        icon: Some(BLUE.into()),
        banner: Some(WHITE.into()),
        count: CARDS,
        draws: 0,
    });
    cx.run_until_parked();
    assert_eq!(host.asked(), 1, "the banner alone");
    assert_eq!(ground(&reader, Some(BLUE), cx), ArtGround::Neutral);
}
