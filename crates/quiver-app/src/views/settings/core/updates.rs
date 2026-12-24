use std::rc::Rc;

use gpui::{App, Context, Entity, WeakEntity};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::{ActionFailure, StartAnswer, StartRequest};
use quiver_state::extensions::version_shown;
use quiver_state::queries::arrow::fetch_arrow_detail;
use quiver_state::queries::mutations::Mutations;
use quiver_state::settings::{QuiverPart, UpdateStep};
use quiver_state::{Error, Result};

use super::{to_failure, CoreSettings};
use crate::model::AppModel;
use crate::views::starting::{self, Asked, AskedFrom};

impl CoreSettings {
    pub(super) fn read_parts(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let entries = self.app.read(cx).services.arrows.entries();
        for part in QuiverPart::ALL {
            let entry = version_shown(&entries, part.namespace())
                .filter(|_| part.is_updated_by(&self.host))
                .cloned();
            if let Some(namespace) = self.card_mut(part).show(entry) {
                self.read_last_run(part, namespace, cx);
            }
        }
        cx.notify();
    }

    fn read_last_run(
        &self,
        part: QuiverPart,
        namespace: String,
        cx: &mut Context<Self>,
    ) {
        let api = self.app.read(cx).services.api.clone();
        self.ask(
            async move { fetch_arrow_detail(api.as_ref(), &namespace).await },
            move |settings, detail, _| {
                if let Ok(detail) = detail {
                    settings.card_mut(part).last_run = detail.last_return;
                }
            },
            cx,
        );
    }

    pub fn take(
        &mut self,
        step: UpdateStep,
        part: QuiverPart,
        cx: &mut Context<Self>,
    ) {
        match step {
            UpdateStep::Check => self.check(part, cx),
            UpdateStep::Update => self.update_part(part, cx),
        }
    }

    fn check(
        &mut self,
        part: QuiverPart,
        cx: &mut Context<Self>,
    ) {
        self.card_mut(part).begin_check();
        let services = &self.app.read(cx).services;
        let mutations = Mutations::new(services.api.clone(), services.queries.clone());
        self.ask(
            async move { mutations.recheck_arrow(part.namespace()).await },
            move |settings, found, _| {
                let found = found.map(|found| {
                    let ahead = found.available.map(|version| version.reference);
                    ahead.filter(|reference| !reference.is_empty())
                });
                settings.card_mut(part).checked(found.map_err(to_failure));
            },
            cx,
        );
        cx.notify();
    }

    fn update_part(
        &mut self,
        part: QuiverPart,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = &self.card(part).entry else {
            return;
        };
        let host = self.app.read(cx).services.host.id();
        let request = StartRequest::new(&host, &entry.namespace, Action::Update);
        self.send_update(part, request, cx);
    }

    fn send_update(
        &mut self,
        part: QuiverPart,
        request: StartRequest,
        cx: &mut Context<Self>,
    ) {
        self.card_mut(part).begin_update();
        let (app, settings) = (self.app.clone(), cx.weak_entity());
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
            cx.update(|cx| tell(&app, &settings, part, asked, answer, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    fn update_answered(
        &mut self,
        part: QuiverPart,
        asked: Asked,
        answer: Result<StartAnswer>,
        cx: &mut Context<Self>,
    ) {
        if self.app.read(cx).services.host.id() != asked.request.host {
            return;
        }
        let card = self.card_mut(part);
        card.is_update_sent = false;
        match answer {
            Ok(StartAnswer::UpToDate) => card.available = None,
            Ok(StartAnswer::ReleaseFailed(failure)) => {
                card.update_error = Some(ActionFailure {
                    status: None,
                    message: failure.detail,
                });
            }
            Err(Error::Replaced { .. }) => {}
            Err(error) => card.update_error = Some(to_failure(error)),
            other => self.hand_over(part, asked, other, cx),
        }
        cx.notify();
    }

    fn hand_over(
        &mut self,
        part: QuiverPart,
        asked: Asked,
        answer: Result<StartAnswer>,
        cx: &mut Context<Self>,
    ) {
        let (app, settings) = (self.app.clone(), cx.weak_entity());
        let on_yes = Rc::new(move |allowed: StartRequest, cx: &mut App| {
            let Some(settings) = settings.upgrade() else {
                return starting::start(&app, allowed, cx);
            };
            settings.update(cx, |settings, cx| settings.send_update(part, allowed, cx));
        });
        self.app.update(cx, |model, cx| {
            starting::answered(model, asked, answer, on_yes, cx);
        });
    }
}

fn tell(
    app: &Entity<AppModel>,
    settings: &WeakEntity<CoreSettings>,
    part: QuiverPart,
    asked: Asked,
    answer: Result<StartAnswer>,
    cx: &mut App,
) {
    let Some(settings) = settings.upgrade() else {
        return app.update(cx, |model, cx| starting::finish(model, asked, answer, cx));
    };
    settings.update(cx, |settings, cx| {
        settings.update_answered(part, asked, answer, cx);
    });
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_state::arrow_details::release_variables::{ReleaseFailure, ReleaseResolveErrorKind};
    use quiver_state::consent::ConsentQuestion;
    use quiver_state::core_api::Method;
    use quiver_state::settings::{SettingsTab, UpdateCard};

    use super::*;
    use crate::model::Route;
    use crate::views::consent::{CONFIRM, CONSENT_MODAL};
    use crate::views::settings::core::testing::{
        check_of, core_settings, failure, nightly, stable, update_of, with_two_versions,
    };
    use crate::views::starting::testing::{core_app, press, wait_for, ModalsOf};

    const CORE: QuiverPart = QuiverPart::Core;

    fn asked() -> Asked {
        Asked {
            request: StartRequest::new("local", &stable(), Action::Update),
            from: AskedFrom::Page(Route::Home),
        }
    }

    fn sent_card() -> UpdateCard {
        let mut card = UpdateCard::default();
        card.available = Some("v2".into());
        card.begin_update();
        card
    }

    fn engine_page() -> Route {
        Route::Settings {
            tab: SettingsTab::Engine,
        }
    }

    #[gpui::test]
    async fn the_update_is_sent_for_the_version_that_is_used(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx).await;
        let settings = core_settings(app, cx);
        settings.update(cx, |settings, cx| {
            settings.take(UpdateStep::Update, CORE, cx);
        });
        core.wait_call(Method::Post, &update_of(&stable())).await;
        assert_eq!(core.calls_to(Method::Post, &update_of(&nightly())), 0);
    }

    #[gpui::test]
    async fn each_part_is_checked_on_its_own(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx).await;
        let settings = core_settings(app, cx);
        settings.update(cx, |settings, cx| {
            settings.take(UpdateStep::Check, QuiverPart::Desktop, cx);
        });
        core.wait_call(Method::Patch, &check_of(QuiverPart::Desktop))
            .await;
        assert_eq!(core.calls_to(Method::Patch, &check_of(CORE)), 0);
        settings.read_with(cx, |settings, _| {
            assert!(!settings.card(CORE).is_check_sent);
        });
    }

    #[gpui::test]
    async fn the_card_shows_what_came_of_its_update(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx).await;
        let settings = core_settings(app, cx);
        let unresolved = ReleaseFailure {
            kind: ReleaseResolveErrorKind::NoAsset,
            detail: "no build for this computer".into(),
        };
        let answered = |available: Option<&str>, update_error| {
            let mut card = UpdateCard::default();
            card.available = available.map(Into::into);
            card.update_error = update_error;
            card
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
            settings.update(cx, |settings, cx| {
                settings.core = sent_card();
                settings.update_answered(CORE, asked(), answer, cx);
                assert_eq!(settings.core, expected);
            });
        }
    }

    #[gpui::test]
    async fn an_answer_of_another_host_is_dropped(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx).await;
        app.update(cx, |model, _| model.services.host.enter("home-lab"));
        let settings = core_settings(app, cx);
        settings.update(cx, |settings, cx| {
            settings.core = sent_card();
            settings.update_answered(CORE, asked(), Ok(StartAnswer::UpToDate), cx);
            assert_eq!(settings.core, sent_card());
        });
    }

    #[gpui::test]
    async fn a_failure_after_a_yes_shows_on_the_card_and_leaves_the_page_open(
        cx: &mut TestAppContext
    ) {
        let (app, core) = with_two_versions(cx).await;
        core.route_error(Method::Post, &update_of(&stable()), 422, "no room left");
        app.update(cx, |model, cx| model.navigate(engine_page(), cx));
        let settings = core_settings(app.clone(), cx);
        let question = StartAnswer::AskConsent(ConsentQuestion {
            arrow: "Quiver Core".into(),
            action: Action::Update,
            groups: Vec::new(),
            permissions: Vec::new(),
        });
        settings.update(cx, |settings, cx| {
            settings.update_answered(CORE, asked(), Ok(question), cx);
        });
        let shown = app.clone();
        let (_, window) = cx.add_window_view(move |_, _| ModalsOf(shown));
        window.run_until_parked();
        press(window, CONFIRM);
        wait_for(&settings, window, |settings| {
            settings.core.update_error.is_some()
        })
        .await;
        settings.read_with(window, |settings, _| {
            let refused = ActionFailure {
                status: Some(422),
                message: "no room left".into(),
            };
            assert_eq!(settings.core.update_error, Some(refused));
        });
        app.read_with(window, |model, _| {
            assert_eq!(model.route(), &engine_page());
            assert!(!model.modals.is_open(CONSENT_MODAL));
        });
    }

    #[gpui::test]
    async fn what_core_refused_is_told_when_the_settings_are_closed(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx).await;
        core.route_error(Method::Post, &update_of(&stable()), 422, "no room left");
        app.update(cx, |model, cx| model.navigate(engine_page(), cx));
        let settings = core_settings(app.clone(), cx);
        settings.update(cx, |settings, cx| {
            settings.take(UpdateStep::Update, CORE, cx);
        });
        drop(settings);
        app.update(cx, |model, cx| model.navigate(Route::Library, cx));
        wait_for(&app, cx, |model| model.toast().is_some()).await;
        app.read_with(cx, |model, _| assert_eq!(model.route(), &Route::Library));
    }
}
