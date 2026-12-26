use gpui::{Context, WeakEntity};
use quiver_state::queries::mutations::Mutations;
use quiver_state::Result;

use super::follow_asked::FollowAsked;
use super::CollectionView;
use crate::bridge::spawn_action;
use crate::model::AppModel;

fn answered(
    asked: &FollowAsked,
    answer: &Result<()>,
    page: &WeakEntity<CollectionView>,
    app: &mut AppModel,
    cx: &mut Context<AppModel>,
) {
    asked.tell(answer, app, cx);
    let Some(page) = page.upgrade() else {
        return;
    };
    let goes_back = app.demo && answer.is_err();
    let back_to = goes_back.then_some(!asked.is_followed);
    page.update(cx, |page, cx| page.follow_answered(back_to, cx));
}

impl CollectionView {
    pub(super) fn set_followed(
        &mut self,
        is_followed: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(detail) = self.detail.snapshot().data else {
            return;
        };
        let app = self.app.read(cx);
        let handle = app.handle().clone();
        let mutations = Mutations::new(app.services.api.clone(), app.services.queries.clone());
        if app.demo {
            self.flip_demo(is_followed);
        }
        let asked = FollowAsked {
            id: self.id.clone(),
            name: detail.item.name,
            is_followed,
        };
        let id = self.id.clone();
        let request = async move {
            match is_followed {
                true => mutations.follow_collection(&id).await,
                false => mutations.unfollow_collection(&id).await,
            }
        };
        self.is_follow_pending = true;
        cx.notify();
        let (app, page) = (self.app.clone(), cx.weak_entity());
        app.update(cx, |_, cx| {
            spawn_action(cx, &handle, request, move |app, answer, cx| {
                answered(&asked, &answer, &page, app, cx);
            });
        });
    }

    fn follow_answered(
        &mut self,
        back_to: Option<bool>,
        cx: &mut Context<Self>,
    ) {
        self.is_follow_pending = false;
        if let Some(is_followed) = back_to {
            self.flip_demo(is_followed);
        }
        cx.notify();
    }

    fn flip_demo(
        &self,
        is_followed: bool,
    ) {
        self.detail.store().update(|read| {
            if let Some(detail) = &mut read.data {
                detail.item.followed = is_followed;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui::{Empty, Entity, TestAppContext, VisualTestContext};
    use quiver_state::core_api::{ApiError, FakeCoreApi, Method};
    use quiver_ui::ToastKind;
    use tokio::sync::Notify;

    use super::*;
    use crate::views::collection::tests::GAMES;
    use crate::views::showing::{click, show};
    use crate::views::starting::testing::{core_app, wait_for};

    const FOLLOW: &str = "/v0/collection/github.com%2Frabbyte%2Fgame-servers/follow";
    const REFUSED: &str = "Couldn't unfollow Game Servers";

    fn refuses_when_told(core: &FakeCoreApi) -> Arc<Notify> {
        let answers = Arc::new(Notify::new());
        let held = answers.clone();
        core.route_fn(Method::Delete, FOLLOW, move |_| {
            let held = held.clone();
            async move {
                held.notified().await;
                Err(ApiError::new("no answer", 503))
            }
        });
        answers
    }

    async fn until_refused(
        app: &Entity<AppModel>,
        window: &mut VisualTestContext,
    ) {
        let told = Some((ToastKind::Error, REFUSED.into()));
        wait_for(app, window, |app| app.toast() == told).await;
        window.run_until_parked();
    }

    fn drawn(
        view: &Entity<CollectionView>,
        window: &VisualTestContext,
    ) -> (Option<bool>, bool) {
        view.read_with(window, |view, _| {
            let read = view.detail.snapshot().data;
            let is_followed = read.map(|read| read.item.followed);
            (is_followed, view.is_follow_pending)
        })
    }

    #[gpui::test]
    async fn the_demo_flips_at_once_and_back_when_it_is_refused(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx).await;
        let answers = refuses_when_told(&core);
        let shown = app.clone();
        let (view, window) = show(cx, |cx| CollectionView::new(shown, GAMES.into(), cx));
        assert_eq!(drawn(&view, window), (Some(true), false));
        click(window, "collection.unfollow");
        assert_eq!(drawn(&view, window), (Some(false), true));
        answers.notify_one();
        until_refused(&app, window).await;
        assert_eq!(drawn(&view, window), (Some(true), false));
    }

    #[gpui::test]
    async fn a_refusal_is_told_after_the_page_was_left(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx).await;
        let answers = refuses_when_told(&core);
        let shown = app.clone();
        let (view, window) = show(cx, |cx| CollectionView::new(shown, GAMES.into(), cx));
        click(window, "collection.unfollow");
        core.wait_call(Method::Delete, FOLLOW).await;
        let page = view.downgrade();
        drop(view);
        window.update(|window, cx| window.replace_root(cx, |_, _| Empty));
        window.run_until_parked();
        assert!(page.upgrade().is_none());
        answers.notify_one();
        until_refused(&app, window).await;
    }
}
