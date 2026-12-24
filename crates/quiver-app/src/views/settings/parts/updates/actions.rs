use std::future::Future;
use std::rc::Rc;

use gpui::{App, Context, Entity, WeakEntity};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::{ActionFailure, StartAnswer, StartRequest};
use quiver_state::arrow_details::{last_run_facts, RunState};
use quiver_state::domain::{ArrowEntry, QUIVER_CORE_NAMESPACE};
use quiver_state::extensions::version_shown;
use quiver_state::queries::arrow::fetch_arrow_detail;
use quiver_state::queries::mutations::Mutations;
use quiver_state::settings::UpdateCard;
use quiver_state::Error;

use crate::bridge::spawn_action;
use crate::model::AppModel;
use crate::views::settings::parts::engine_actions::to_failure;
use crate::views::settings::SettingsView;
use crate::views::starting::{self, Asked, AskedFrom};

fn version_used(entries: &[ArrowEntry]) -> String {
    version_shown(entries, QUIVER_CORE_NAMESPACE).map_or_else(
        || QUIVER_CORE_NAMESPACE.to_owned(),
        |entry| entry.namespace.clone(),
    )
}

impl SettingsView {
    pub(super) fn card(
        &mut self,
        cx: &Context<Self>,
    ) -> &mut UpdateCard {
        let host = self.app.read(cx).services.host.id();
        self.core.follow_host(&host);
        &mut self.core
    }

    fn ask<R: Send + 'static>(
        &mut self,
        work: impl Future<Output = R> + Send + 'static,
        show: impl FnOnce(&mut UpdateCard, R) + 'static,
        cx: &mut Context<Self>,
    ) {
        let host = self.card(cx).host.clone();
        let handle = self.app.read(cx).handle().clone();
        spawn_action(cx, &handle, work, move |view: &mut Self, result, cx| {
            let card = view.card(cx);
            if card.host == host {
                show(card, result);
                cx.notify();
            }
        });
    }

    pub(super) fn read_last_run(
        &mut self,
        row: &ArrowEntry,
        cx: &mut Context<Self>,
    ) {
        let key = (RunState::from(row.state), row.version.clone());
        let card = self.card(cx);
        if card.last_run_for.as_ref() == Some(&key) {
            return;
        }
        card.last_run_for = Some(key);
        let api = self.app.read(cx).services.api.clone();
        let namespace = row.namespace.clone();
        let read = async move { fetch_arrow_detail(api.as_ref(), &namespace).await };
        self.ask(
            read,
            |card, detail| {
                if let Ok(detail) = detail {
                    card.last_run = detail.last_return.as_ref().map(last_run_facts);
                }
            },
            cx,
        );
    }

    pub(super) fn recheck(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.card(cx).begin_recheck();
        let services = &self.app.read(cx).services;
        let mutations = Mutations::new(services.api.clone(), services.queries.clone());
        let check = async move { mutations.recheck_arrow(QUIVER_CORE_NAMESPACE).await };
        self.ask(
            check,
            |card, found| {
                card.recheck_pending = false;
                match found {
                    Err(err) => card.recheck_error = Some(to_failure(err)),
                    Ok(found) => {
                        let ahead = found.available.map(|version| version.reference);
                        card.available = ahead.filter(|reference| !reference.is_empty());
                    }
                }
            },
            cx,
        );
        cx.notify();
    }

    pub(super) fn run_update(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let services = &self.app.read(cx).services;
        let namespace = version_used(&services.arrows.entries());
        let request = StartRequest::new(&services.host.id(), &namespace, Action::Update);
        self.send_update(request, cx);
    }

    fn send_update(
        &mut self,
        request: StartRequest,
        cx: &mut Context<Self>,
    ) {
        self.card(cx).begin_update();
        let (app, view) = (self.app.clone(), cx.weak_entity());
        let model = app.read(cx);
        let (starts, from) = (model.services.starts.clone(), AskedFrom::page_of(model));
        let sent = request.clone();
        let answer = model
            .handle()
            .spawn(async move { starts.start(&sent).await });
        cx.spawn(async move |_, cx| {
            let Ok(answer) = answer.await else {
                return;
            };
            let asked = Asked { request, from };
            cx.update(|cx| tell(&app, &view, asked, answer, cx)).ok();
        })
        .detach();
        cx.notify();
    }

    fn update_answered(
        &mut self,
        asked: Asked,
        answer: quiver_state::Result<StartAnswer>,
        cx: &mut Context<Self>,
    ) {
        let card = self.card(cx);
        if card.host != asked.request.host {
            return;
        }
        card.update_pending = false;
        match answer {
            Ok(StartAnswer::UpToDate) => card.available = None,
            Ok(StartAnswer::ReleaseFailed(failure)) => {
                card.update_error = Some(ActionFailure {
                    status: None,
                    message: failure.detail,
                });
            }
            Err(Error::Replaced { .. }) => {}
            Err(err) => card.update_error = Some(to_failure(err)),
            other => self.hand_over(asked, other, cx),
        }
        cx.notify();
    }

    fn hand_over(
        &mut self,
        asked: Asked,
        answer: quiver_state::Result<StartAnswer>,
        cx: &mut Context<Self>,
    ) {
        let (app, view) = (self.app.clone(), cx.weak_entity());
        let on_yes = Rc::new(move |allowed: StartRequest, cx: &mut App| {
            let Some(view) = view.upgrade() else {
                return starting::start(&app, allowed, cx);
            };
            view.update(cx, |view, cx| view.send_update(allowed, cx));
        });
        self.app.update(cx, |model, cx| {
            starting::answered(model, asked, answer, on_yes, cx)
        });
    }
}

fn tell(
    app: &Entity<AppModel>,
    view: &WeakEntity<SettingsView>,
    asked: Asked,
    answer: quiver_state::Result<StartAnswer>,
    cx: &mut App,
) {
    let Some(view) = view.upgrade() else {
        return app.update(cx, |model, cx| starting::finish(model, asked, answer, cx));
    };
    view.update(cx, |view, cx| view.update_answered(asked, answer, cx));
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_state::arrow_details::release_variables::{ReleaseFailure, ReleaseResolveErrorKind};
    use quiver_state::consent::ConsentQuestion;
    use quiver_state::core_api::Method;
    use quiver_state::domain::ArrowState;
    use quiver_state::settings::SettingsTab;

    use super::*;
    use crate::model::Route;
    use crate::views::consent::{CONFIRM, CONSENT_MODAL};
    use crate::views::settings::parts::updates::testing::{
        failure, nightly, settings, stable, update_of, with_two_versions, LONG_AGO, TODAY,
    };
    use crate::views::starting::testing::{core_app, press, wait_for, ModalsOf};

    fn asked() -> Asked {
        Asked {
            request: StartRequest::new("local", &stable(), Action::Update),
            from: AskedFrom::Page(Route::Home),
        }
    }

    fn pending_card(host: &str) -> UpdateCard {
        UpdateCard {
            host: host.into(),
            available: Some("v2".into()),
            update_pending: true,
            ..UpdateCard::default()
        }
    }

    #[test]
    fn the_version_that_is_used_is_the_one_that_is_updated() {
        let version = |namespace: String, used: &str| ArrowEntry {
            namespace,
            state: ArrowState::Ready,
            last_used_at: Some(used.into()),
            ..ArrowEntry::default()
        };
        let versions = [version(nightly(), LONG_AGO), version(stable(), TODAY)];
        assert_eq!(version_used(&versions), stable());
        assert_eq!(version_used(&[]), QUIVER_CORE_NAMESPACE);
    }

    #[gpui::test]
    async fn the_update_is_sent_for_the_version_that_is_used(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx);
        let view = settings(app, cx);
        view.update(cx, |view, cx| view.run_update(cx));
        core.wait_call(Method::Post, &update_of(&stable())).await;
        assert_eq!(core.calls_to(Method::Post, &update_of(&nightly())), 0);
    }

    #[gpui::test]
    fn the_card_shows_what_came_of_its_update(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx);
        let view = settings(app, cx);
        let unresolved = ReleaseFailure {
            kind: ReleaseResolveErrorKind::NoAsset,
            detail: "no build for this computer".into(),
        };
        let answered = |available: Option<&str>, update_error| UpdateCard {
            available: available.map(Into::into),
            update_pending: false,
            update_error,
            ..pending_card("local")
        };
        for (answer, expected) in [
            (Ok(StartAnswer::Sent), answered(Some("v2"), None)),
            (Ok(StartAnswer::UpToDate), answered(None, None)),
            (
                Ok(StartAnswer::ReleaseFailed(unresolved)),
                answered(Some("v2"), Some(failure("no build for this computer"))),
            ),
            (
                Err(Error::Replaced {
                    namespace: stable(),
                }),
                answered(Some("v2"), None),
            ),
            (
                Err(Error::HostChanged),
                answered(Some("v2"), Some(to_failure(Error::HostChanged))),
            ),
        ] {
            view.update(cx, |view, cx| {
                view.core = pending_card("local");
                view.update_answered(asked(), answer, cx);
                assert_eq!(view.core, expected);
            });
        }
    }

    #[gpui::test]
    fn a_card_drops_the_answer_of_another_host(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx);
        app.update(cx, |model, _| model.services.host.enter("home-lab"));
        let view = settings(app, cx);
        view.update(cx, |view, cx| {
            view.core = pending_card("home-lab");
            view.update_answered(asked(), Ok(StartAnswer::UpToDate), cx);
            assert_eq!(view.core, pending_card("home-lab"));
        });
    }

    #[gpui::test]
    async fn a_failure_after_a_yes_shows_on_the_card_and_leaves_the_page_open(
        cx: &mut TestAppContext
    ) {
        let (app, core) = with_two_versions(cx);
        core.route_error(Method::Post, &update_of(&stable()), 422, "no room left");
        let page = Route::Settings {
            tab: SettingsTab::Engine,
        };
        app.update(cx, |model, cx| model.navigate(page.clone(), cx));
        let view = settings(app.clone(), cx);
        let question = StartAnswer::AskConsent(ConsentQuestion {
            arrow: "Quiver Core".into(),
            action: Action::Update,
            groups: Vec::new(),
            permissions: Vec::new(),
        });
        view.update(cx, |view, cx| {
            view.update_answered(asked(), Ok(question), cx);
        });
        let shown = app.clone();
        let (_, window) = cx.add_window_view(move |_, _| ModalsOf(shown));
        window.run_until_parked();
        press(window, CONFIRM);
        wait_for(&view, window, |view| view.core.update_error.is_some()).await;
        view.read_with(window, |view, _| {
            let refused = ActionFailure {
                status: Some(422),
                message: "no room left".into(),
            };
            assert_eq!(view.core.update_error, Some(refused));
        });
        app.read_with(window, |model, _| {
            assert_eq!(model.route(), &page);
            assert!(!model.modals.is_open(CONSENT_MODAL));
        });
    }

    #[gpui::test]
    async fn what_core_refused_is_told_when_the_settings_are_closed(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx);
        core.route_error(Method::Post, &update_of(&stable()), 422, "no room left");
        let page = Route::Settings {
            tab: SettingsTab::Engine,
        };
        app.update(cx, |model, cx| model.navigate(page, cx));
        let view = settings(app.clone(), cx);
        view.update(cx, |view, cx| view.run_update(cx));
        drop(view);
        app.update(cx, |model, cx| model.navigate(Route::Library, cx));
        wait_for(&app, cx, |model| model.toast().is_some()).await;
        app.read_with(cx, |model, _| assert_eq!(model.route(), &Route::Library));
    }
}
