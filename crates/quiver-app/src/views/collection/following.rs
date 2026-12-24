use gpui::Context;
use quiver_state::i18n::en::design;
use quiver_state::i18n::Params;
use quiver_state::queries::mutations::Mutations;
use quiver_ui::ToastKind;

use super::CollectionView;
use crate::bridge::spawn_action;

impl CollectionView {
    pub(super) fn set_followed(
        &mut self,
        is_followed: bool,
        cx: &mut Context<Self>,
    ) {
        let app = self.app.read(cx);
        let handle = app.handle().clone();
        let mutations = Mutations::new(app.services.api.clone(), app.services.queries.clone());
        if app.demo {
            self.flip_demo(is_followed);
        }
        let id = self.id.clone();
        let request = async move {
            match is_followed {
                true => mutations.follow_collection(&id).await,
                false => mutations.unfollow_collection(&id).await,
            }
        };
        self.is_follow_pending = true;
        cx.notify();
        spawn_action(cx, &handle, request, move |view: &mut Self, result, cx| {
            view.is_follow_pending = false;
            cx.notify();
            match result {
                Ok(()) => view.tell(is_followed, cx),
                Err(error) => log::warn!("following {} failed: {error}", view.id),
            }
        });
    }

    fn tell(
        &self,
        is_followed: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(detail) = self.detail.snapshot().data else {
            return;
        };
        let key = match is_followed {
            true => design::COLLECTION_FOLLOWED,
            false => design::COLLECTION_UNFOLLOWED,
        };
        let name = Params::new().with("name", detail.item.name);
        self.app.update(cx, |app, cx| {
            let words = app.translator.t_with(key, &name);
            app.show_toast(ToastKind::Success, words, cx);
        });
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
