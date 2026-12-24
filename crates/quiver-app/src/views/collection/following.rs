use gpui::Context;
use quiver_state::i18n::en::design;
use quiver_state::i18n::{Key, Params};
use quiver_state::queries::mutations::Mutations;
use quiver_ui::ToastKind;

use super::CollectionView;
use crate::bridge::spawn_action;

fn told(is_followed: bool) -> Key {
    match is_followed {
        true => design::COLLECTION_FOLLOWED,
        false => design::COLLECTION_UNFOLLOWED,
    }
}

fn failed(is_followed: bool) -> Key {
    match is_followed {
        true => design::COLLECTION_FOLLOW_FAILED,
        false => design::COLLECTION_UNFOLLOW_FAILED,
    }
}

impl CollectionView {
    pub(super) fn set_followed(
        &mut self,
        is_followed: bool,
        cx: &mut Context<Self>,
    ) {
        let app = self.app.read(cx);
        let handle = app.handle().clone();
        let mutations = Mutations::new(app.services.api.clone(), app.services.queries.clone());
        let is_demo = app.demo;
        if is_demo {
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
                Ok(()) => view.tell(ToastKind::Success, told(is_followed), cx),
                Err(error) => {
                    log::warn!(
                        "following {} failed: {}",
                        view.id,
                        error.without_what_core_said()
                    );
                    if is_demo {
                        view.flip_demo(!is_followed);
                    }
                    view.tell(ToastKind::Error, failed(is_followed), cx);
                }
            }
        });
    }

    fn tell(
        &self,
        kind: ToastKind,
        key: Key,
        cx: &mut Context<Self>,
    ) {
        let Some(detail) = self.detail.snapshot().data else {
            return;
        };
        let name = Params::new().with("name", detail.item.name);
        self.app.update(cx, |app, cx| {
            let words = app.translator.t_with(key, &name);
            app.show_toast(kind, words, cx);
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
