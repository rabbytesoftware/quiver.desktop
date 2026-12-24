//! The header block: identity at the left, banner art at the right, then the Follow button.

use gpui::prelude::*;
use gpui::{div, hsla, px, Context, FontWeight, IntoElement};
use quiver_state::collection::{build_hero, HeroModel};
use quiver_state::domain::CollectionDetail;
use quiver_state::i18n::en::design;
use quiver_state::tile::hue_for;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    ActiveQuiver, Button, ButtonSize, Icon, IconButton, IconButtonLook, IconName, Photo, Tag,
    TagTone, TrackedText,
};

use crate::bridge::spawn_action;
use crate::views::collection::CollectionView;
use crate::views::hero_fit::{banner_art, Fit, BANNER_GAP, BANNER_H, BANNER_W};

const FOLLOW_INFO: &str = "Following keeps this collection under Collections. Unfollowing only removes it from that list; the arrows you installed from it stay in your library.";

fn follow_group(
    view: &CollectionView,
    hero: &HeroModel,
    cx: &mut Context<CollectionView>,
) -> impl IntoElement {
    let p = cx.quiver().palette;
    let tip = view
        .app
        .read(cx)
        .t(quiver_state::i18n::en::arrow::ACTION_INFO);
    let info = IconButton::new("collection-follow-info", IconName::Info)
        .look(IconButtonLook::Dialog)
        .selected(view.info_open)
        .tooltip(quiver_ui::tooltip(tip.clone()))
        .on_click(cx.listener(|this, _, _, cx| this.toggle_info(cx)))
        .child(probe("collection.follow.info", Kind::Button, tip, true, ""));
    div()
        .relative()
        .flex()
        .items_center()
        .child(follow_button(view, hero, cx))
        .child(info)
        .when(view.info_open, |d| {
            d.child(
                quiver_ui::layer(
                    div()
                        .id("collection.follow.popover-card")
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| this.set_info(false, cx)))
                        .absolute()
                        .left_0()
                        .top(px(48.))
                        .w(px(300.))
                        .p(px(14.))
                        .rounded(px(12.))
                        .bg(p.card)
                        .text_color(p.foreground)
                        .text_size(px(12.5))
                        .line_height(px(18.))
                        .border_1()
                        .border_color(p.line)
                        .shadow(vec![gpui::BoxShadow {
                            color: gpui::black().opacity(0.18),
                            offset: gpui::point(px(0.), px(8.)),
                            blur_radius: px(28.),
                            spread_radius: px(0.),
                        }])
                        .child(FOLLOW_INFO)
                        .child(probe(
                            "collection.follow.popover",
                            Kind::Other,
                            "Info",
                            true,
                            "",
                        )),
                )
                .with_priority(2),
            )
        })
}

fn follow_button(
    view: &CollectionView,
    hero: &HeroModel,
    cx: &mut Context<CollectionView>,
) -> Button {
    let label = view.app.read(cx).t(hero.follow.label);
    let was_followed = hero.follow.checked;
    let ns = view.id.clone();
    let mut button = Button::new("collection-follow")
        .size(ButtonSize::Large)
        .disabled(!hero.follow.enabled);
    if hero.follow.checked {
        button = button.child(Icon::new(IconName::Check));
    }
    button
        .label(label.clone())
        .child(probe(
            "collection.follow",
            Kind::Button,
            label,
            hero.follow.enabled,
            if was_followed { "checked" } else { "" },
        ))
        .on_click(cx.listener(move |this, _, _, cx| {
            let (mutations, handle) = {
                let a = this.app.read(cx);
                (
                    quiver_state::queries::mutations::Mutations::new(
                        a.services.api.clone(),
                        a.services.queries.clone(),
                    ),
                    a.handle().clone(),
                )
            };
            this.follow_pending = true;
            if this.demo {
                this.flip_followed();
            }
            let ns = ns.clone();
            spawn_action(
                cx,
                &handle,
                async move {
                    if was_followed {
                        mutations.unfollow_collection(&ns).await
                    } else {
                        mutations.follow_collection(&ns).await
                    }
                },
                |this: &mut CollectionView, result, cx| {
                    this.follow_pending = false;
                    if let Err(err) = result {
                        log::warn!("following {} failed: {err}", this.id);
                    }
                    cx.notify();
                },
            );
            cx.notify();
        }))
}

pub fn hero(
    view: &CollectionView,
    detail: &CollectionDetail,
    fit: Fit,
    cx: &mut Context<CollectionView>,
) -> impl IntoElement {
    let p = cx.quiver().palette;
    let model = build_hero(detail, view.follow_pending);
    let hue = f32::from(hue_for(&detail.item.namespace) % 360) / 360.;
    let count = view
        .app
        .read(cx)
        .translator
        .t_count(design::COLLECTION_ARROWS, model.arrow_count);
    let initials: String = detail
        .item
        .name
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect();
    let monogram = div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .rounded(px(10.))
        .bg(hsla(hue, 0.55, 0.42, 1.))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(16.))
        .font_weight(FontWeight::BOLD)
        .text_color(gpui::white())
        .child(initials);
    // Old `ArrowIcon`: `media.icon` replaces the monogram once it has loaded; until then, or if it cannot, the
    // monogram shows.
    let icon_url = detail.media.icon.clone().filter(|i| !i.is_empty());
    let identity = div()
        .flex()
        .items_center()
        .gap(px(16.))
        .child(
            div()
                .relative()
                .flex_none()
                .size(px(44.))
                .child(match icon_url {
                    Some(url) => Photo::new(url)
                        .radius(10.)
                        .stand_in(monogram)
                        .into_any_element(),
                    None => monogram.into_any_element(),
                }),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    TrackedText::new(detail.item.name.clone(), 17., 22., -0.2, p.foreground)
                        .weight(FontWeight::SEMIBOLD),
                )
                .child(
                    div()
                        .font_family("JetBrains Mono")
                        .text_size(px(11.))
                        .text_color(p.muted_foreground)
                        .child(detail.item.namespace.clone()),
                ),
        );
    let mut meta = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(Tag::new(count));
    if model.unresolved > 0 {
        meta = meta
            .child(Tag::new(format!("{} unresolved", model.unresolved)).tone(TagTone::Negative));
    }
    let left = div()
        .flex()
        .flex_col()
        .gap(px(14.))
        // Flexible, as on arrow details: the text takes what the banner leaves, it does not fix its own width.
        .flex_1()
        .min_w_0()
        .child(identity)
        .child(meta)
        .when(!detail.item.description.is_empty(), |d| {
            d.child(
                div()
                    .max_w(px(390.))
                    .text_size(px(14.5))
                    .line_height(px(21.))
                    .text_color(p.foreground.opacity(0.8))
                    .child(detail.item.description.clone()),
            )
        })
        .when(!model.maintainers.is_empty(), |d| {
            d.child(
                div()
                    .flex()
                    .gap(px(6.))
                    .text_size(px(12.))
                    .child(div().text_color(p.muted_foreground).child("Maintained by"))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(model.maintainers.join(", ")),
                    ),
            )
        })
        .child(
            div()
                .mt(px(4.))
                .flex()
                .child(follow_group(view, &model, cx)),
        );
    // Old `collection-banner`: the image as a cover background; the drawn card only until it loads.
    let card = quiver_ui::TileArt::new(
        detail.item.name.clone(),
        detail.item.namespace.clone(),
        detail
            .item
            .name
            .chars()
            .next()
            .map(|c| c.to_uppercase().collect::<String>())
            .unwrap_or_else(|| "?".into()),
        f32::from(hue_for(&detail.item.namespace)),
    );
    let image = detail.media.banner.as_deref().filter(|b| !b.is_empty());
    let beside = image.is_some() && fit.banner_beside;
    let text = div()
        .relative()
        .flex()
        .gap(px(BANNER_GAP))
        // The banner's height beside it, so the Follow button sits where the old hero put it.
        .when(beside, |d| d.min_h(px(BANNER_H)))
        .child(left)
        .children(beside.then(|| banner_art("collection.banner", &card, BANNER_W, image, None)));
    if image.is_some() && !beside {
        // A narrow window, or one the sidebar leaves too little of: the banner above, the content's width,
        // exactly as arrow details stacks it.
        div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .child(banner_art(
                "collection.banner",
                &card,
                fit.content,
                image,
                None,
            ))
            .child(text)
            .into_any_element()
    } else {
        text.into_any_element()
    }
}
