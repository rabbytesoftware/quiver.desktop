use gpui::Context;
use quiver_state::i18n::en::design;
use quiver_state::i18n::{Key, Params};
use quiver_state::Result;
use quiver_ui::ToastKind;

use crate::model::AppModel;

pub(super) struct FollowAsked {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) is_followed: bool,
}

impl FollowAsked {
    fn told(&self) -> Key {
        match self.is_followed {
            true => design::COLLECTION_FOLLOWED,
            false => design::COLLECTION_UNFOLLOWED,
        }
    }

    fn failed(&self) -> Key {
        match self.is_followed {
            true => design::COLLECTION_FOLLOW_FAILED,
            false => design::COLLECTION_UNFOLLOW_FAILED,
        }
    }

    pub(super) fn tell(
        &self,
        answer: &Result<()>,
        app: &mut AppModel,
        cx: &mut Context<AppModel>,
    ) {
        let name = Params::new().with("name", self.name.clone());
        let Err(error) = answer else {
            let words = app.translator.t_with(self.told(), &name);
            return app.show_toast(ToastKind::Success, words, cx);
        };
        log::warn!("following {} failed: {error}", self.id);
        let words = app.translator.t_with(self.failed(), &name);
        app.show_toast(ToastKind::Error, words, cx);
    }
}
