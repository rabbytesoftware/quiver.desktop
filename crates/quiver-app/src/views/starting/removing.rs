use std::future::Future;

use gpui::{App, Context, Entity};
use quiver_state::arrow_details::invoke::Starts;
use quiver_state::arrow_details::tries::{FailedTry, Tried, TryFailure};
use quiver_state::extensions::removal_question;

use super::answers::show_failure;
use crate::bridge::spawn_action;
use crate::model::{AppModel, Route};

struct Removal {
    host: String,
    arrow: String,
    tried: Tried,
    from: Route,
}

impl Removal {
    fn new(
        model: &AppModel,
        namespace: &str,
        tried: Tried,
    ) -> Self {
        Self {
            host: model.services.host.id(),
            arrow: namespace.into(),
            tried,
            from: model.route().clone(),
        }
    }

    fn send<W>(
        self,
        model: &AppModel,
        remove: impl FnOnce(Starts, String, String) -> W,
        cx: &mut Context<AppModel>,
    ) where
        W: Future<Output = Option<TryFailure>> + Send + 'static,
    {
        let starts = model.services.starts.clone();
        let work = remove(starts, self.host.clone(), self.arrow.clone());
        spawn_action(cx, model.handle(), work, move |model, failure, cx| {
            self.ended(model, failure, cx);
        });
    }

    fn ended(
        self,
        model: &mut AppModel,
        failure: Option<TryFailure>,
        cx: &mut Context<AppModel>,
    ) {
        let Some(failure) = failure else {
            return;
        };
        let failed = FailedTry {
            arrow: self.arrow,
            tried: self.tried,
            failure,
        };
        if model.services.host.id() == self.host {
            show_failure(model, &self.from, &failed, cx);
        }
    }
}

pub(super) fn uninstall(
    app: &Entity<AppModel>,
    namespace: &str,
    cx: &mut App,
) {
    app.update(cx, |model, cx| {
        let question = removal_question(&model.services.arrows.entries(), namespace);
        if question.is_needed() {
            return model.open_arrow(namespace, None, cx);
        }
        let remove = |starts: Starts, host: String, namespace: String| async move {
            TryFailure::of_removal(&starts.uninstall(&host, &namespace).await)
        };
        Removal::new(model, namespace, Tried::Uninstall).send(model, remove, cx);
    });
}

pub(super) fn remove_from_library(
    app: &Entity<AppModel>,
    namespace: &str,
    cx: &mut App,
) {
    app.update(cx, |model, cx| {
        let remove = |starts: Starts, host: String, namespace: String| async move {
            TryFailure::of_leaving(&starts.remove_from_library(&host, &namespace).await)
        };
        Removal::new(model, namespace, Tried::RemoveFromLibrary).send(model, remove, cx);
    });
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_state::arrow_details::ArrowActionKind;
    use quiver_state::core_api::Method;
    use quiver_state::domain::{ArrowState, RuntimeUpdate};
    use quiver_state::persistence::ArrowCatalogRecord;

    use super::*;
    use crate::views::starting::run;
    use crate::views::starting::testing::{core_app, wait_for, GAME, UNINSTALL_GAME};

    const APP: &str = "github.com/char2cs/crowbar";
    const JIRA: &str = "github.com/acme/crowbar-jira@stable";
    const GAME_PATH: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable";

    #[gpui::test]
    async fn uninstalling_is_sent_for_an_arrow_without_extensions(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx);
        cx.update(|cx| run(&app, GAME, ArrowActionKind::Uninstall, cx));
        core.wait_call(Method::Post, UNINSTALL_GAME).await;
    }

    #[gpui::test]
    async fn a_removal_core_refuses_opens_the_page_of_the_arrow(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx);
        let page = Route::arrow(GAME);
        let refusal = TryFailure::Refused("another arrow needs it".into());
        for (kind, method, path) in [
            (ArrowActionKind::Uninstall, Method::Post, UNINSTALL_GAME),
            (
                ArrowActionKind::RemoveFromLibrary,
                Method::Delete,
                GAME_PATH,
            ),
        ] {
            core.route_error(method, path, 422, "another arrow needs it");
            app.update(cx, |model, cx| model.navigate(Route::Home, cx));
            cx.update(|cx| run(&app, GAME, kind, cx));
            wait_for(&app, cx, |model| model.route() == &page).await;
            app.read_with(cx, |model, _| {
                let failed = model.services.starts.tries().failed("local", GAME);
                let failure = failed.map(|failed| failed.failure);
                assert_eq!(failure.as_ref(), Some(&refusal), "{path}");
            });
        }
    }

    #[gpui::test]
    fn what_a_host_refused_opens_nothing_once_another_is_shown(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx);
        app.update(cx, |model, cx| {
            let refused = Some(TryFailure::Refused("no".into()));
            let removal = Removal {
                host: "another".into(),
                ..Removal::new(model, GAME, Tried::Uninstall)
            };
            removal.ended(model, refused, cx);
            assert_eq!(model.route(), &Route::Home);
        });
    }

    #[gpui::test]
    fn uninstalling_an_app_with_extensions_opens_its_page(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx);
        let owned = format!("{APP}@stable");
        app.update(cx, |model, _| {
            let row = |namespace: &str, parent: Option<String>| ArrowCatalogRecord {
                namespace: namespace.into(),
                parent,
                ..ArrowCatalogRecord::default()
            };
            let arrows = &model.services.arrows;
            arrows.show_rows(&[row(&owned, None), row(JIRA, Some(owned.clone()))]);
            arrows.seed_initial_state(RuntimeUpdate {
                namespace: JIRA.into(),
                state: ArrowState::Ready,
                ..RuntimeUpdate::default()
            });
        });
        cx.update(|cx| run(&app, &owned, ArrowActionKind::Uninstall, cx));
        app.read_with(cx, |model, _| {
            assert_eq!(model.route(), &Route::arrow(owned))
        });
        assert_eq!(core.calls(), []);
    }
}
