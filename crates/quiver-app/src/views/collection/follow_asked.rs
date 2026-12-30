use gpui::Context;
use quiver_state::i18n::en::design;
use quiver_state::i18n::{Key, Params};
use quiver_state::refused::RefusedPress;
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
        let press = RefusedPress::of(words, error, &app.translator);
        app.refuse(press, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::testing::demo_app;
    use crate::views::refused::testing::Refusals;
    use gpui::TestAppContext;

    #[gpui::test]
    async fn what_was_done_is_told_with_the_name_of_the_collection(cx: &mut TestAppContext) {
        let app = demo_app(cx).await;
        for (is_followed, words) in [
            (true, "Following Game Servers"),
            (false, "Unfollowed Game Servers"),
        ] {
            let asked = FollowAsked {
                id: "github.com/rabbyte/game-servers".into(),
                name: "Game Servers".into(),
                is_followed,
            };
            app.update(cx, |app, cx| asked.tell(&Ok(()), app, cx));
            let told = app.read_with(cx, |app, _| app.toast());
            assert_eq!(told, Some((ToastKind::Success, words.into())));
        }
    }

    #[gpui::test]
    async fn a_refusal_is_told_with_the_name_of_the_collection(cx: &mut TestAppContext) {
        let app = demo_app(cx).await;
        let mut refusals = Refusals::of(&app, cx);
        for (is_followed, title) in [
            (true, "Couldn't follow Game Servers"),
            (false, "Couldn't unfollow Game Servers"),
        ] {
            let asked = FollowAsked {
                id: "github.com/rabbyte/game-servers".into(),
                name: "Game Servers".into(),
                is_followed,
            };
            let refused = Err(quiver_state::Error::HostChanged);
            app.update(refusals.window, |app, cx| asked.tell(&refused, app, cx));
            let reason = "Another host is in use.";
            refusals.is_told_alone(title, reason).await;
        }
    }
}
