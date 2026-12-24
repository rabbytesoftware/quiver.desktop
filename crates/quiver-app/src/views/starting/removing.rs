use std::future::Future;

use gpui::{App, Context, Entity, Window};
use quiver_state::arrow_details::invoke::Starts;
use quiver_state::arrow_details::reading::Stay;
use quiver_state::arrow_details::removal::Removal as Kind;
use quiver_state::arrow_details::tries::{FailedTry, Tried, TryFailure};
use quiver_state::extensions::removal_question;
use quiver_state::i18n::en::arrow_page::failed_tries::ANOTHER_HOST;
use quiver_state::i18n::Params;
use quiver_ui::ToastKind;
use tokio::runtime::Handle;

use super::answers::{show_failure, tell_when_core_is_away};
use super::AskedFrom;
use crate::bridge::spawn_action;
use crate::model::AppModel;
use crate::views::removal::{self, AskedRemoval};

#[derive(Clone)]
struct Removal {
    host: String,
    arrow: String,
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
        Self {
            host: model.services.host.id(),
            arrow: namespace.into(),
            name: model.services.arrows.name_of(namespace),
            kind,
            from,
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
) -> Option<AskedRemoval> {
    if app.update(cx, tell_when_core_is_away) {
        return None;
    }
    let model = app.read(cx);
    let removal = Removal::new(model, namespace, kind, from);
    let question = removal_question(&model.services.arrows.entries(), namespace, kind);
    let on = app.clone();
    let go = move |cx: &mut App| on.update(cx, |model, cx| removal.clone().go(model, cx));
    if !question.is_needed() {
        go(cx);
        return None;
    }
    let asked = removal::ask(app, question, go, window, cx)?;
    withdraw_when_it_leaves(app, namespace.to_owned(), asked.clone(), cx);
    Some(asked)
}

fn withdraw_when_it_leaves(
    app: &Entity<AppModel>,
    arrow: String,
    asked: AskedRemoval,
    cx: &mut App,
) {
    let model = app.read(cx);
    let (arrows, starts) = (model.services.arrows.clone(), model.services.starts.clone());
    let (host, handle) = (model.services.host.id(), model.handle().clone());
    let mut rows = arrows.store().subscribe();
    let mut stay = Stay::of(arrows, &arrow);
    let app = app.clone();
    cx.spawn(async move |cx| {
        while asked.is_open() && !is_gone(&stay, &starts, &host, &arrow, &handle).await {
            if rows.changed().await.is_err() {
                return;
            }
            stay.look_again();
        }
        cx.update(|cx| asked.withdraw(&app, cx)).ok();
    })
    .detach();
}

async fn is_gone(
    stay: &Stay,
    starts: &Starts,
    host: &str,
    arrow: &str,
    handle: &Handle,
) -> bool {
    if !stay.is_over() {
        return false;
    }
    let (starts, host, asked) = (starts.clone(), host.to_owned(), arrow.to_owned());
    let asking = handle.spawn(async move { starts.has_left(&host, &asked).await });
    match asking.await {
        Ok(Ok(has_left)) => has_left,
        Ok(Err(err)) => {
            let why = err.without_what_core_said();
            log::warn!("{arrow}: whether it has left could not be read: {why}");
            false
        }
        Err(err) => {
            log::error!("{arrow}: whether it has left could not be asked: {err}");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Empty, TestAppContext};
    use quiver_state::core_api::Method;
    use quiver_state::domain::ConnectionStatus;

    use super::*;
    use crate::model::Route;
    use crate::views::starting::testing::{
        core_app, is_not_installed, wait_for, GAME, GAME_PATH, UNINSTALL_GAME,
    };

    #[gpui::test]
    async fn uninstalling_is_sent_for_an_arrow_without_extensions(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx).await;
        let (_, window) = cx.add_window_view(|_, _| Empty);
        window.update(|window, cx| {
            let from = AskedFrom::page_of(app.read(cx));
            remove_from(&app, GAME, Kind::Uninstall, from, window, cx);
        });
        core.wait_call(Method::Post, UNINSTALL_GAME).await;
    }

    #[gpui::test]
    async fn a_removal_core_refuses_opens_the_page_of_the_arrow(cx: &mut TestAppContext) {
        let (app, core) = core_app(cx).await;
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
    async fn another_host_is_named_as_the_reason_before_a_core_that_is_away(
        cx: &mut TestAppContext
    ) {
        let (app, core) = core_app(cx).await;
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
    async fn what_a_host_refused_opens_nothing_once_another_is_shown(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx).await;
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
}
