use gpui::{App, Entity};
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_ui::ArtHeader;

use super::art::art_of;
use super::shown_arrow::ShownArrow;
use crate::model::AppModel;

pub(super) fn dialog_header(
    cross: &'static str,
    art_width: f32,
    arrow: &Entity<ShownArrow>,
    close: fn(&Entity<AppModel>, &mut App),
    cx: &App,
) -> Option<ArtHeader> {
    let shown = arrow.read(cx);
    let (detail, hero) = (shown.detail()?, &shown.page()?.hero);
    let surface = shown.banner().read(cx).surface();
    let app = shown.app().clone();
    let label = app.read(cx).t(text::CLOSE);
    let header = ArtHeader::new(art_width, art_of(hero, detail), surface)
        .source(hero.address.clone())
        .on_close(cross, label, move |_, _, cx| close(&app, cx));
    Some(header)
}
