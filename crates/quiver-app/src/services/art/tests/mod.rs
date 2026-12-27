mod icon_host;
mod shown_cards;

use std::cell::Cell;
use std::rc::Rc;

use gpui::{Entity, TestAppContext, VisualTestContext};
use quiver_theme::gradient::Backing;
use quiver_theme::{Color, Mode, Tint, Tokens};
use quiver_ui::AskedTint;

use self::icon_host::IconHost;
use self::shown_cards::ShownCards;
use super::ArtReader;

const RED_HUE: f32 = 25.0;
const CARDS: usize = 3;
const BLUE: &str = "http://icons.example/1d63ed";
const GREY: &str = "http://icons.example/808080";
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
        count: CARDS,
        draws: 0,
    })
}

fn tint(
    reader: &Entity<ArtReader>,
    icon: Option<&str>,
    cards: &Entity<ShownCards>,
    cx: &mut VisualTestContext,
) -> Tint {
    let asked = AskedTint {
        hue: RED_HUE,
        icon: icon.map(|icon| icon.to_owned().into()),
        asker: cards.entity_id(),
    };
    cx.update(|_, cx| ArtReader::answer(reader, &asked, cx))
}

#[gpui::test]
async fn drawn_art_is_neutral_until_its_icon_is_read_and_then_has_its_colour(
    cx: &mut TestAppContext
) {
    let blue = Tint::of(Color::from_bytes([0x1d, 0x63, 0xed]));
    let hash = Tint::of_hue(RED_HUE);
    let host = IconHost::install(cx);
    let reader = reader(cx);
    for (icon, before, after) in [
        (Some(BLUE), Tint::GREY, blue),
        (Some(GREY), Tint::GREY, Tint::GREY),
        (Some(MISSING), Tint::GREY, hash),
        (None, hash, hash),
    ] {
        let door = host.shut();
        let (cards, cx) = visit(icon, cx);
        assert_eq!(tint(&reader, icon, &cards, cx), before, "{icon:?}");
        let draws = cards.read_with(cx, |cards, _| cards.draws);
        drop(door);
        cx.run_until_parked();
        assert_eq!(tint(&reader, icon, &cards, cx), after, "{icon:?}");
        let later = cards.read_with(cx, |cards, _| cards.draws);
        assert_eq!(later > draws, icon.is_some(), "{icon:?}: drawn again");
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
