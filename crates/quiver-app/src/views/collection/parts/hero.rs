use gpui::prelude::*;
use gpui::{div, Context, Hsla, Window};
use quiver_state::collection::{follow_label, unresolved_count};
use quiver_state::domain::CollectionDetail;
use quiver_state::i18n::en::design;
use quiver_state::i18n::Params;
use quiver_state::tile::{build_tile, TileInput};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    BannerRole, Button, ButtonSize, ButtonTone, IconName, LargeCard, LargeCardFit, Tag, TagTone,
};

use crate::views::banner_controls::BannerControls;
use crate::views::collection::CollectionView;
use crate::views::grid_page::content_width;
use crate::views::tiles;

const FOLLOW: &str = "collection.follow";
const UNFOLLOW: &str = "collection.unfollow";

pub(in crate::views::collection) fn hero(
    view: &CollectionView,
    detail: &CollectionDetail,
    window: &Window,
    cx: &Context<CollectionView>,
) -> LargeCard {
    let item = &detail.item;
    let banner = detail.media.banner.clone().filter(|url| !url.is_empty());
    let card = TileInput {
        banner,
        icon: detail.media.icon.clone(),
        ..TileInput::from_collection_item(item, String::new())
    };
    let surface = view.banner.read(cx).surface();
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
        _ => card.note(div().flex().child(Tag::new(words).tone(TagTone::OnBanner))),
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
    let (id, icon, state) = match is_followed {
        true => (UNFOLLOW, IconName::Check, "checked"),
        false => (FOLLOW, IconName::Plus, ""),
    };
    let is_free = !view.is_follow_pending;
    let reported = probe(id, Kind::Button, label.clone(), is_free, state);
    Button::new(id)
        .tone(ButtonTone::Banner(BannerRole::Main, ink))
        .size(ButtonSize::Large)
        .height(height)
        .disabled(!is_free)
        .child(BannerControls::icon(icon))
        .label(label)
        .child(reported)
        .on_click(cx.listener(move |view, _, _, cx| view.set_followed(!is_followed, cx)))
}

#[cfg(test)]
mod tests {
    use gpui::{Entity, TestAppContext};
    use quiver_state::core_api::Method;
    use quiver_ui::ToastKind;

    use super::{FOLLOW, UNFOLLOW};
    use crate::views::collection::tests::GAMES;
    use crate::views::collection::CollectionView;
    use crate::views::showing::{click, show};
    use crate::views::starting::testing::{core_app, wait_for};

    const FOLLOWING: &str = "/v0/collection/github.com%2Frabbyte%2Fgame-servers/follow";

    fn is_followed(
        view: &Entity<CollectionView>,
        cx: &TestAppContext,
    ) -> Option<bool> {
        view.read_with(cx, |view, _| {
            view.detail.snapshot().data.map(|read| read.item.followed)
        })
    }

    #[gpui::test]
    async fn a_follow_that_fails_is_told(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx).await;
        let shown = app.clone();
        let (view, window) = show(cx, |cx| CollectionView::new(shown, GAMES.into(), cx));
        let refused = (
            UNFOLLOW,
            "Couldn't unfollow Game Servers",
            ToastKind::Error,
            true,
        );
        let left = (
            UNFOLLOW,
            "Unfollowed Game Servers",
            ToastKind::Success,
            false,
        );
        let lost = (
            FOLLOW,
            "Couldn't follow Game Servers",
            ToastKind::Error,
            false,
        );
        core.route_error(Method::Delete, FOLLOWING, 503, "no answer");
        core.route_error(Method::Post, FOLLOWING, 503, "no answer");
        for (button, line, kind, expected) in [refused, left, lost] {
            if kind == ToastKind::Success {
                core.route_status(Method::Delete, FOLLOWING, 204, None);
            }
            click(window, button);
            let told = Some((kind, line.into()));
            wait_for(&app, window, |app| app.toast() == told).await;
            window.run_until_parked();
            assert_eq!(is_followed(&view, window), Some(expected), "{line}");
        }
    }

    #[gpui::test]
    async fn follow_flips_and_says_so(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx).await;
        let shown = app.clone();
        let (view, window) = show(cx, |cx| CollectionView::new(shown, GAMES.into(), cx));
        core.route_status(Method::Delete, FOLLOWING, 204, None);
        click(window, UNFOLLOW);
        wait_for(&app, window, |app| app.toast().is_some()).await;
        let toast = app.read_with(window, |app, _| app.toast());
        assert_eq!(
            toast,
            Some((ToastKind::Success, "Unfollowed Game Servers".into()))
        );
        assert_eq!(is_followed(&view, window), Some(false));
    }
}
