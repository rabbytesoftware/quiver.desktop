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
        let reason = error.without_what_core_said();
        log::warn!("following {} failed: {reason}", self.id);
        let words = app.translator.t_with(self.failed(), &name);
        app.show_toast(ToastKind::Error, words, cx);
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_state::Error;

    use super::*;
    use crate::demo::testing::demo_app;

    #[gpui::test]
    async fn each_answer_is_told_with_the_name_of_the_collection(cx: &mut TestAppContext) {
        let app = demo_app(cx).await;
        let refused = || Err(Error::HostChanged);
        for (is_followed, answer, kind, words) in [
            (true, Ok(()), ToastKind::Success, "Following Game Servers"),
            (false, Ok(()), ToastKind::Success, "Unfollowed Game Servers"),
            (
                true,
                refused(),
                ToastKind::Error,
                "Couldn't follow Game Servers",
            ),
            (
                false,
                refused(),
                ToastKind::Error,
                "Couldn't unfollow Game Servers",
            ),
        ] {
            let asked = FollowAsked {
                id: "github.com/rabbyte/game-servers".into(),
                name: "Game Servers".into(),
                is_followed,
            };
            app.update(cx, |app, cx| asked.tell(&answer, app, cx));
            let told = app.read_with(cx, |app, _| app.toast());
            assert_eq!(told, Some((kind, words.into())));
        }
    }
}
