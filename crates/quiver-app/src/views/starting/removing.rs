use std::future::Future;

use gpui::{App, Context, Entity, Task, Window};
use quiver_state::arrow_details::invoke::Starts;
use quiver_state::arrow_details::removal::{can_still_go, is_still_offered, Removal as Kind};
use quiver_state::arrow_details::tries::{FailedTry, Tried, TryFailure};
use quiver_state::domain::{ArrowDetail, ArrowEntry};
use quiver_state::extensions::removal_question;
use quiver_state::i18n::en::arrow_page::failed_tries::ANOTHER_HOST;
use quiver_state::i18n::Params;
use quiver_ui::ToastKind;

use super::answers::{show_failure, tell_when_core_is_away};
use super::{AskedFrom, RemovalAsked};
use crate::bridge::spawn_action;
use crate::model::AppModel;
use crate::views::removal::{self, Asking};

#[derive(Clone)]
struct Removal {
    host: String,
    arrow: String,
    row: Option<ArrowEntry>,
    name: String,
    kind: Kind,
    from: AskedFrom,
}

impl Removal {
    fn new(
        model: &AppModel,
        namespace: &str,
        kind: Kind,
        from: AskedFrom,
    ) -> Self {
        let arrows = &model.services.arrows;
        let row = arrows.row_of_card(namespace);
        let arrow = row.as_ref().map_or(namespace, |row| &row.namespace);
        Self {
            host: model.services.host.id(),
            arrow: arrow.into(),
            name: arrows.name_of(arrow),
            row,
            kind,
            from,
        }
    }

    fn is_overtaken_since(
        &self,
        asked_about: &ArrowDetail,
        model: &AppModel,
    ) -> bool {
        let services = &model.services;
        if services.host.id() != self.host {
            return false;
        }
        let row = services.arrows.row_of_card(&self.arrow);
        let listed = row.as_ref().map_or(&self.arrow, |row| &row.namespace);
        let downloads = services.downloads.of(&self.host);
        let job = downloads.active_job(listed);
        !is_still_offered(self.kind, asked_about, row.as_ref(), job)
    }

    fn can_still_be_asked(
        &self,
        model: &AppModel,
    ) -> bool {
        if model.services.host.id() != self.host || model.removals.holds(&self.host, &self.arrow) {
            return false;
        }
        let row = model.services.arrows.row_of_card(&self.arrow);
        can_still_go(self.kind, self.row.as_ref(), row.as_ref())
    }

    fn asking(
        self,
        app: Entity<AppModel>,
        cx: &App,
    ) -> Option<Asking> {
        let model = app.read(cx);
        if !self.can_still_be_asked(model) {
            log::info!("{} can no longer be removed", self.arrow);
            return None;
        }
        let question = removal_question(&model.services.arrows.entries(), &self.arrow, self.kind);
        let on_yes = Box::new(move |cx: &mut App| {
            let removal = self.clone();
            app.update(cx, |model, cx| removal.go(model, cx));
        });
        Some(Asking { question, on_yes })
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

    fn go(
        self,
        model: &mut AppModel,
        cx: &mut Context<AppModel>,
    ) {
        if model.services.host.id() != self.host {
            log::warn!("{} is on {}, which is not in use", self.arrow, self.host);
            return self.tell_another_host(model, cx);
        }
        if tell_when_core_is_away(model, cx) {
            return;
        }
        self.from.close_its_dialog(model, cx);
        model.landings.forget(&self.host, &self.arrow);
        model.removals.begin(&self.host, &self.arrow);
        match self.kind {
            Kind::Uninstall => {
                let remove = |starts: Starts, host: String, arrow: String| async move {
                    TryFailure::of_removal(&starts.uninstall(&host, &arrow).await)
                };
                self.send(model, remove, cx);
            }
            Kind::RemoveFromLibrary => {
                let remove = |starts: Starts, host: String, arrow: String| async move {
                    TryFailure::of_leaving(&starts.remove_from_library(&host, &arrow).await)
                };
                self.send(model, remove, cx);
            }
        }
    }

    fn go_if_still_offered(
        self,
        asked_about: &ArrowDetail,
        model: &mut AppModel,
        cx: &mut Context<AppModel>,
    ) {
        if self.is_overtaken_since(asked_about, model) {
            return log::info!("{} no longer allows its removal", self.arrow);
        }
        self.go(model, cx);
    }

    fn tried(&self) -> Tried {
        match self.kind {
            Kind::Uninstall => Tried::Uninstall,
            Kind::RemoveFromLibrary => Tried::RemoveFromLibrary,
        }
    }

    fn tell_another_host(
        &self,
        model: &mut AppModel,
        cx: &mut Context<AppModel>,
    ) {
        let line = self.tried().failed_line(&self.name, &model.translator);
        let told = Params::new().with("line", line);
        let told = model.translator.t_with(ANOTHER_HOST, &told);
        model.show_toast(ToastKind::Error, told, cx);
    }

    fn ended(
        self,
        model: &mut AppModel,
        failure: Option<TryFailure>,
        cx: &mut Context<AppModel>,
    ) {
        model.removals.end(&self.host, &self.arrow);
        cx.notify();
        let Some(failure) = failure else {
            return;
        };
        let failed = FailedTry {
            tried: self.tried(),
            shown_on: self.arrow.clone(),
            acts_on: self.arrow,
            failure,
        };
        if model.services.host.id() == self.host {
            show_failure(model, &self.from, &failed, cx);
        }
    }
}

pub fn remove_from(
    app: &Entity<AppModel>,
    namespace: &str,
    kind: Kind,
    from: AskedFrom,
    window: &mut Window,
    cx: &mut App,
) {
    if app.update(cx, tell_when_core_is_away) {
        return;
    }
    let model = app.read(cx);
    let removal = Removal::new(model, namespace, kind, from);
    let question = removal_question(&model.services.arrows.entries(), &removal.arrow, kind);
    if !question.is_needed() {
        return app.update(cx, |model, cx| removal.go(model, cx));
    }
    let on = app.clone();
    let at_its_turn = move |cx: &mut App| removal.asking(on, cx);
    removal::ask(app, at_its_turn, window, cx).detach();
}

pub fn ask_and_remove(
    app: &Entity<AppModel>,
    at_its_turn: impl FnOnce(&App) -> Option<RemovalAsked> + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Task<()> {
    let on = app.clone();
    let asking = move |cx: &mut App| asking_about(on, at_its_turn(cx)?, cx);
    removal::ask(app, asking, window, cx)
}

fn asking_about(
    app: Entity<AppModel>,
    asked: RemovalAsked,
    cx: &mut App,
) -> Option<Asking> {
    if app.update(cx, tell_when_core_is_away) {
        return None;
    }
    let model = app.read(cx);
    let arrows = &model.services.arrows;
    let Some(row) = arrows.row_of_card(&asked.detail.namespace) else {
        let gone = &asked.detail.namespace;
        log::warn!("{gone} left the library before it was asked about");
        return None;
    };
    let question = removal_question(&arrows.entries(), &row.namespace, asked.kind);
    let removal = Removal::new(model, &row.namespace, asked.kind, asked.from);
    if model.removals.holds(&removal.host, &removal.arrow) {
        log::info!("{} is being removed already", removal.arrow);
        return None;
    }
    let on_yes = Box::new(move |cx: &mut App| {
        let removal = removal.clone();
        app.update(cx, |model, cx| {
            removal.go_if_still_offered(&asked.detail, model, cx);
        });
    });
    Some(Asking { question, on_yes })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui::{Empty, TestAppContext};
    use quiver_state::core_api::{ApiResult, Method};
    use quiver_state::domain::{ArrowState, ConnectionStatus, LOCAL_CONNECTION_ID};
    use quiver_state::library::placement::{AwaitedLanding, Landing};
    use quiver_state::library::tree::TreeNode;
    use quiver_ui::AlertAnswer;
    use tokio::sync::Notify;

    use super::*;
    use crate::model::Route;
    use crate::views::alert_in_hand::AlertInHand;
    use crate::views::starting::testing::{
        core_app, is_not_installed, keep, wait_for, GAME, GAME_PATH, UNINSTALL_GAME,
    };

    #[gpui::test]
    async fn uninstalling_is_sent_for_an_arrow_without_extensions(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx);
        let (_, window) = cx.add_window_view(|_, _| Empty);
        window.update(|window, cx| {
            let from = AskedFrom::page_of(app.read(cx));
            remove_from(&app, GAME, Kind::Uninstall, from, window, cx);
        });
        core.wait_call(Method::Post, UNINSTALL_GAME).await;
    }

    #[gpui::test]
    async fn a_removal_core_refuses_opens_the_page_of_the_arrow(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx);
        is_not_installed(&core);
        let page = Route::arrow(GAME);
        let refusal = TryFailure::Refused("another arrow needs it".into());
        for (kind, method, path) in [
            (Kind::Uninstall, Method::Post, UNINSTALL_GAME),
            (Kind::RemoveFromLibrary, Method::Delete, GAME_PATH),
        ] {
            core.route_error(method, path, 422, "another arrow needs it");
            app.update(cx, |model, cx| model.navigate(Route::Home, cx));
            app.update(cx, |model, cx| {
                Removal::new(model, GAME, kind, AskedFrom::page_of(model)).go(model, cx);
            });
            wait_for(&app, cx, |model| model.route() == &page).await;
            app.read_with(cx, |model, _| {
                let failed = model.services.starts.tries().failed("local", GAME);
                let failure = failed.map(|failed| failed.failure);
                assert_eq!(failure.as_ref(), Some(&refusal), "{path}");
            });
        }
    }

    #[gpui::test]
    fn another_host_is_named_as_the_reason_before_a_core_that_is_away(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx);
        app.update(cx, |model, cx| {
            model
                .services
                .status
                .set_status(ConnectionStatus::Disconnected);
            let removal = Removal {
                host: "another".into(),
                ..Removal::new(model, GAME, Kind::Uninstall, AskedFrom::page_of(model))
            };
            let line = Tried::Uninstall.failed_line(&removal.name, &model.translator);
            let told = Params::new().with("line", line);
            let told = model.translator.t_with(ANOTHER_HOST, &told);
            removal.go(model, cx);
            assert_eq!(model.toast(), Some((ToastKind::Error, told.into())));
        });
        assert_eq!(core.calls_to(Method::Post, UNINSTALL_GAME), 0);
    }

    #[gpui::test]
    fn what_a_host_refused_opens_nothing_once_another_is_shown(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx);
        app.update(cx, |model, cx| {
            let refused = Some(TryFailure::Refused("no".into()));
            let removal = Removal {
                host: "another".into(),
                ..Removal::new(model, GAME, Kind::Uninstall, AskedFrom::page_of(model))
            };
            removal.ended(model, refused, cx);
            assert_eq!(model.route(), &Route::Home);
        });
    }

    fn rows_after_landing(model: &mut AppModel) -> Vec<TreeNode> {
        let services = &model.services;
        model
            .landings
            .land(LOCAL_CONNECTION_ID, &services.arrows, &services.library);
        services.library.store().snapshot().nodes
    }

    #[gpui::test]
    fn a_removal_forgets_the_place_that_still_waits(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx);
        for kind in [Kind::Uninstall, Kind::RemoveFromLibrary] {
            app.update(cx, |model, cx| {
                keep(model, &[(GAME, None)]);
                let library = &model.services.library;
                library.enter(LOCAL_CONNECTION_ID);
                library.edit(|tree| tree.nodes = vec![TreeNode::arrow("a"), TreeNode::arrow(GAME)]);
                let before = library.store().snapshot().nodes;
                model.landings.expect(AwaitedLanding {
                    host: LOCAL_CONNECTION_ID.into(),
                    arrow: GAME.into(),
                    landing: Landing::Before("a".into()),
                    asked_after_read: 0,
                });
                Removal::new(model, GAME, kind, AskedFrom::page_of(model)).go(model, cx);
                assert_eq!(rows_after_landing(model), before, "{kind:?}");
            });
        }
    }

    #[gpui::test]
    async fn a_row_in_other_capitals_is_still_found(cx: &mut TestAppContext) {
        let alert = cx.update(AlertInHand::install);
        let (app, core) = core_app(cx);
        app.update(cx, |model, _| keep(model, &[(GAME, None)]));
        let detail = ArrowDetail {
            namespace: "GitHub.com/Acme/Game@stable".into(),
            state: ArrowState::Ready,
            user_installed: true,
            ..ArrowDetail::default()
        };
        let (_, window) = cx.add_window_view(|_, _| Empty);
        window.update(|window, cx| {
            let from = AskedFrom::page_of(app.read(cx));
            let asked = RemovalAsked {
                detail,
                kind: Kind::Uninstall,
                from,
            };
            ask_and_remove(&app, move |_| Some(asked), window, cx).detach();
        });
        let title = alert.question().map(|asked| asked.title);
        assert_eq!(title, Some("Uninstall game?".into()));
        alert.answer(AlertAnswer::Go, window);
        core.wait_call(Method::Post, UNINSTALL_GAME).await;
    }

    const NO_CONTENT: u16 = 204;

    fn is_answered(model: &AppModel) -> bool {
        !model.removals.holds(LOCAL_CONNECTION_ID, GAME)
    }

    #[gpui::test]
    async fn a_bare_name_in_other_capitals_removes_its_row(cx: &mut TestAppContext) {
        let alert = cx.update(AlertInHand::install);
        let (app, core) = core_app(cx);
        is_not_installed(&core);
        app.update(cx, |model, _| keep(model, &[(GAME, None)]));
        let (_, window) = cx.add_window_view(|_, _| Empty);
        for (kind, method, path) in [
            (Kind::Uninstall, Method::Post, UNINSTALL_GAME),
            (Kind::RemoveFromLibrary, Method::Delete, GAME_PATH),
        ] {
            window.update(|window, cx| {
                let from = AskedFrom::page_of(app.read(cx));
                remove_from(&app, "GitHub.com/Acme/Game", kind, from, window, cx);
            });
            if kind == Kind::RemoveFromLibrary {
                alert.answer(AlertAnswer::Go, window);
            }
            core.wait_call(method, path).await;
            wait_for(&app, window, is_answered).await;
        }
    }

    #[gpui::test]
    async fn an_arrow_without_a_row_is_asked_about_by_its_name(cx: &mut TestAppContext) {
        let alert = cx.update(AlertInHand::install);
        let (app, core) = core_app(cx);
        is_not_installed(&core);
        app.update(cx, |model, _| keep(model, &[]));
        let (_, window) = cx.add_window_view(|_, _| Empty);
        window.update(|window, cx| {
            let from = AskedFrom::page_of(app.read(cx));
            remove_from(&app, GAME, Kind::RemoveFromLibrary, from, window, cx);
        });
        let title = alert.question().map(|asked| asked.title);
        assert_eq!(title, Some("Remove game?".into()));
        alert.answer(AlertAnswer::Go, window);
        core.wait_call(Method::Delete, GAME_PATH).await;
    }

    #[gpui::test]
    async fn a_second_question_about_an_arrow_that_is_leaving_is_left_out(cx: &mut TestAppContext) {
        let alert = cx.update(AlertInHand::install);
        let (app, core) = core_app(cx);
        is_not_installed(&core);
        let answers = Arc::new(Notify::new());
        let held = answers.clone();
        core.route_fn(Method::Delete, GAME_PATH, move |_| {
            let held = held.clone();
            async move {
                held.notified().await;
                let (status, data) = (NO_CONTENT, None);
                Ok(ApiResult { status, data })
            }
        });
        app.update(cx, |model, _| keep(model, &[(GAME, None)]));
        let (_, window) = cx.add_window_view(|_, _| Empty);
        let asked = |kind, app: &Entity<AppModel>, cx: &App| RemovalAsked {
            detail: ArrowDetail {
                namespace: GAME.into(),
                state: ArrowState::Ready,
                user_installed: true,
                ..ArrowDetail::default()
            },
            kind,
            from: AskedFrom::page_of(app.read(cx)),
        };
        window.update(|window, cx| {
            let from = AskedFrom::page_of(app.read(cx));
            remove_from(
                &app,
                GAME,
                Kind::RemoveFromLibrary,
                from.clone(),
                window,
                cx,
            );
            remove_from(&app, GAME, Kind::RemoveFromLibrary, from, window, cx);
            let dropped = asked(Kind::Uninstall, &app, cx);
            ask_and_remove(&app, move |_| Some(dropped), window, cx).detach();
        });
        alert.answer(AlertAnswer::Go, window);
        assert_eq!(alert.question(), None);
        answers.notify_one();
        wait_for(&app, window, is_answered).await;
        assert_eq!(core.calls_to(Method::Delete, GAME_PATH), 1);
    }
}
