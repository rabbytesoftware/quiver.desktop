use gpui::prelude::*;
use gpui::{Context, Hsla, Window};
use quiver_state::collection::{follow_label, unresolved_count};
use quiver_state::domain::CollectionDetail;
use quiver_state::i18n::en::design;
use quiver_state::i18n::Params;
use quiver_state::tile::{build_tile, TileInput};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    BannerRole, Button, ButtonSize, ButtonTone, Icon, IconName, LargeCard, LargeCardFit, Tag,
    TagTone,
};

use crate::views::collection::CollectionView;
use crate::views::grid_page::content_width;
use crate::views::tiles;

pub(in crate::views::collection) fn hero(
    view: &CollectionView,
    detail: &CollectionDetail,
    window: &Window,
    cx: &mut Context<CollectionView>,
) -> LargeCard {
    let item = &detail.item;
    let banner = detail.media.banner.clone().filter(|url| !url.is_empty());
    let card = TileInput {
        banner: banner.clone(),
        icon: detail.media.icon.clone(),
        ..TileInput::from_collection_item(item, String::new())
    };
    let surface = view
        .banner
        .update(cx, |shown, cx| shown.follow(banner.as_deref(), cx));
    let app = view.app.read(cx);
    let fit = LargeCardFit::page(content_width(app, window));
    let ink = LargeCard::ink(surface.as_ref());
    let unresolved = unresolved_count(detail);
    let words = app
        .translator
        .t_with(design::COLLECTION_UNRESOLVED, &Params::count(unresolved));
    let follow = follow_button(view, item.followed, ink, fit.control_height, cx);
    let card = LargeCard::new(
        "collection.hero",
        fit,
        tiles::art(&build_tile(&card)),
        surface,
    )
    .source(item.namespace.clone())
    .description(item.description.clone())
    .child(follow);
    match unresolved {
        0 => card,
        _ => card.note(Tag::new(words).tone(TagTone::OnBanner)),
    }
}

fn follow_button(
    view: &CollectionView,
    is_followed: bool,
    ink: Hsla,
    height: f32,
    cx: &Context<CollectionView>,
) -> Button {
    let label = view.app.read(cx).t(follow_label(is_followed));
    let (icon, state) = match is_followed {
        true => (IconName::Check, "checked"),
        false => (IconName::Plus, ""),
    };
    let is_free = !view.is_follow_pending;
    let reported = probe(
        "collection.follow",
        Kind::Button,
        label.clone(),
        is_free,
        state,
    );
    Button::new("collection.follow")
        .tone(ButtonTone::Banner(BannerRole::Main, ink))
        .size(ButtonSize::Large)
        .height(height)
        .disabled(!is_free)
        .child(Icon::new(icon))
        .label(label)
        .child(reported)
        .on_click(cx.listener(move |view, _, _, cx| view.set_followed(!is_followed, cx)))
}
