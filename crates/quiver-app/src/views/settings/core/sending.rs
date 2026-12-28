use std::rc::Rc;

use gpui::{App, Context, Entity, WeakEntity};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::{StartAnswer, StartRequest};
use quiver_state::arrow_details::tries::ClosedRun;
use quiver_state::domain::ConnectionStatus;
use quiver_state::settings::{QuiverPart, UpdateCard};
use quiver_state::Result;

use super::CoreSettings;
use crate::model::AppModel;
use crate::views::starting::{self, Asked, AskedFrom};

impl CoreSettings {
    pub(super) fn update_part(
        &mut self,
        part: QuiverPart,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = &self.updates.card(part).entry else {
            return;
        };
        let host = self.app.read(cx).services.host.id();
        let request = StartRequest::new(&host, &entry.namespace, Action::Update).named(&entry.name);
        self.send_update(part, request, cx);
    }

    fn takes(
        &self,
        part: QuiverPart,
        allowed: &StartRequest,
        cx: &App,
    ) -> bool {
        let status = self.app.read(cx).services.status.status();
        let is_core_there = status != ConnectionStatus::Disconnected;
        let (host, row) = (&allowed.host, &allowed.namespace);
        is_core_there || self.updates.is_showing(part, host, row)
    }

    fn send_update(
        &mut self,
        part: QuiverPart,
        request: StartRequest,
        cx: &mut Context<Self>,
    ) {
        let (host, row) = (&request.host, &request.namespace);
        let is_showing = self.updates.is_showing(part, host, row);
        let shown = is_showing.then_some(self.updates.card(part));
        let before = shown.cloned().unwrap_or_default();
        self.updates.begin_update(part, host, row);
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
            cx.update(|cx| {
                if UpdateCard::has_begun(&answer) {
                    close_what_failed(&before, &asked.request, app.read(cx));
                }
                tell(&app, &settings, part, asked, answer, cx);
            })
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
        let card = self.updates.card_mut(part);
        let is_overtaken = card.is_overtaken(&answer);
        card.answered(&answer);
        self.read_jobs(cx);
        cx.notify();
        if !is_overtaken {
            self.hand_over(part, asked, answer, cx);
        }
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
            let settings = settings
                .upgrade()
                .filter(|settings| settings.read(cx).takes(part, &allowed, cx));
            let Some(settings) = settings else {
                return starting::start(&app, allowed, cx);
            };
            settings.update(cx, |settings, cx| settings.send_update(part, allowed, cx));
        });
        self.app.update(cx, |model, cx| {
            starting::answered(model, asked, answer, on_yes, cx);
        });
    }
}

fn close_what_failed(
    before: &UpdateCard,
    request: &StartRequest,
    app: &AppModel,
) {
    if let Some(failed) = before.newest_job.failed_update() {
        app.services
            .downloads
            .close_failure(&request.host, &failed.job);
    }
    if let Some(last) = before.failed_run() {
        let run = ClosedRun::of(last);
        let tries = app.services.starts.tries();
        tries.close_run(&request.host, &request.namespace, &run);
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
    let finish = |asked, answer, cx: &mut App| {
        app.update(cx, |model, cx| starting::finish(model, asked, answer, cx));
    };
    let Some(settings) = settings.upgrade() else {
        return finish(asked, answer, cx);
    };
    let (host, row) = (&asked.request.host, &asked.request.namespace);
    settings.update(cx, |settings, _| settings.updates.answer_came(host, row));
    if !settings.read(cx).updates.is_showing(part, host, row) {
        let from = AskedFrom::Elsewhere;
        return finish(Asked { from, ..asked }, answer, cx);
    }
    settings.update(cx, |settings, cx| {
        settings.update_answered(part, asked, answer, cx);
    });
}

#[cfg(test)]
mod tests {
    use std::future::pending;

    use gpui::{AppContext as _, Empty, TestAppContext};
    use quiver_state::consent::ConsentQuestion;
    use quiver_state::core_api::{ApiError, FakeCoreApi, Method};
    use quiver_state::domain::ArrowEntry;
    use quiver_state::settings::{Release, SettingsTab, UpdateStep};
    use quiver_state::Error;

    use super::*;
    use crate::model::Route;
    use crate::views::alert_in_hand::AlertInHand;
    use crate::views::consent::{CONFIRM, CONSENT_MODAL};
    use crate::views::refused::testing::{is_told_alone, Refusals};
    use crate::views::settings::core::testing::{
        core_settings, know, nightly, stable, update_of, with_two_versions,
    };
    use crate::views::starting::testing::{core_app, press, wait_for, ModalsOf, PageAndModals};

    const CORE: QuiverPart = QuiverPart::Core;
    const TITLE: &str = "Couldn't update quiver.core";
    const ANOTHER_HOST: &str = "Another host is in use.";

    fn asked() -> Asked {
        Asked {
            request: StartRequest::new("local", &stable(), Action::Update),
            from: AskedFrom::Page(Route::Home),
        }
    }

    fn question() -> StartAnswer {
        StartAnswer::AskConsent(ConsentQuestion {
            arrow: "Quiver Core".into(),
            action: Action::Update,
            groups: Vec::new(),
            permissions: Vec::new(),
        })
    }

    fn sent_card() -> UpdateCard {
        let mut card = UpdateCard::default();
        card.available = Some(Release::named("v2"));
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
    async fn a_refusal_is_told_in_an_alert_and_leaves_the_card_and_the_page_alone(
        cx: &mut TestAppContext
    ) {
        let (app, _core) = core_app(cx).await;
        app.update(cx, |model, cx| model.navigate(engine_page(), cx));
        let settings = core_settings(app.clone(), cx);
        let mut refusals = Refusals::of(&app, cx);
        settings.update(refusals.window, |settings, cx| {
            *settings.updates.card_mut(CORE) = sent_card();
            settings.update_answered(CORE, asked(), Err(Error::HostChanged), cx);
            let mut wanted = sent_card();
            wanted.answered(&Err(Error::HostChanged));
            assert_eq!(settings.updates.card(CORE), &wanted);
        });
        refusals.is_told_alone(TITLE, ANOTHER_HOST).await;
        app.read_with(refusals.window, |model, _| {
            assert_eq!(model.route(), &engine_page());
        });
    }

    #[gpui::test]
    async fn an_answer_of_another_host_leaves_the_card_alone(cx: &mut TestAppContext) {
        let (app, _core) = with_two_versions(cx).await;
        let settings = core_settings(app.clone(), cx);
        let host = app.read_with(cx, |app, _| app.services.host.clone());
        host.enter("lab");
        wait_for(&settings, cx, |settings| settings.host == "lab").await;
        settings.update(cx, |settings, _| {
            settings.updates.begin_update(CORE, "lab", &stable());
        });
        let shown = settings.downgrade();
        cx.update(|cx| tell(&app, &shown, CORE, asked(), Ok(StartAnswer::UpToDate), cx));
        settings.read_with(cx, |settings, _| {
            assert!(settings.updates.card(CORE).is_update_sent);
        });
    }

    #[gpui::test]
    async fn an_answer_that_comes_while_the_host_changes_ends_the_wait(cx: &mut TestAppContext) {
        let (app, _core) = with_two_versions(cx).await;
        let settings = core_settings(app.clone(), cx);
        let host = app.read_with(cx, |app, _| app.services.host.clone());
        settings.update(cx, |settings, _| {
            settings.updates.begin_update(CORE, "local", &stable());
        });
        host.enter("lab");
        let shown = settings.downgrade();
        cx.update(|cx| tell(&app, &shown, CORE, asked(), Ok(StartAnswer::Sent), cx));
        for id in ["lab", "local"] {
            host.enter(id);
            wait_for(&settings, cx, |settings| settings.host == id).await;
        }
        settings.read_with(cx, |settings, _| {
            assert!(!settings.updates.card(CORE).is_update_sent);
        });
    }

    #[gpui::test]
    async fn an_answer_for_a_row_that_is_not_shown_any_more_is_told_elsewhere(
        cx: &mut TestAppContext
    ) {
        let (app, _core) = with_two_versions(cx).await;
        app.update(cx, |model, cx| model.navigate(engine_page(), cx));
        let settings = core_settings(app.clone(), cx);
        settings.update(cx, |settings, cx| {
            settings.update_answered(CORE, asked(), Ok(question()), cx);
        });
        assert!(app.read_with(cx, |model, _| model.modals.is_open(CONSENT_MODAL)));
        let asked = Asked {
            request: StartRequest::new("local", &nightly(), Action::Update),
            from: AskedFrom::Page(engine_page()),
        };
        let shown = settings.downgrade();
        let refused = Error::Api(ApiError::new("no room left", 422));
        let mut refusals = Refusals::of(&app, cx);
        refusals.window.update(|_, cx| {
            let before = settings.read(cx).updates.clone();
            tell(&app, &shown, CORE, asked, Err(refused), cx);
            assert_eq!(settings.read(cx).updates, before);
        });
        refusals.is_told_alone(TITLE, "No room left.").await;
        app.read_with(refusals.window, |model, _| {
            assert_eq!(model.route(), &engine_page());
        });
    }

    async fn say_yes_to_a_row_that_is_not_shown(
        status: ConnectionStatus,
        cx: &mut TestAppContext,
    ) -> (Entity<AppModel>, FakeCoreApi, Entity<CoreSettings>) {
        let (app, core) = with_two_versions(cx).await;
        know(&core, &nightly());
        core.route_error(Method::Post, &update_of(&nightly()), 422, "no room left");
        app.update(cx, |model, cx| {
            model.services.status.set_status(status);
            model.navigate(engine_page(), cx);
        });
        let settings = core_settings(app.clone(), cx);
        let asked = Asked {
            request: StartRequest::new("local", &nightly(), Action::Update),
            from: AskedFrom::Page(engine_page()),
        };
        settings.update(cx, |settings, cx| {
            settings.update_answered(CORE, asked, Ok(question()), cx);
        });
        let shown = app.clone();
        let (_, window) = cx.add_window_view(move |_, _| ModalsOf(shown));
        window.run_until_parked();
        press(window, CONFIRM);
        let is_told = |model: &AppModel| model.toast().is_some() || model.route() != &engine_page();
        wait_for(&app, window, is_told).await;
        (app, core, settings)
    }

    #[gpui::test]
    async fn a_yes_for_a_row_that_is_not_shown_any_more_leaves_the_page_and_the_card_alone(
        cx: &mut TestAppContext
    ) {
        use ConnectionStatus::{Disconnected, Ready};
        for (status, sent) in [(Ready, 1), (Disconnected, 0)] {
            let (app, core, settings) = say_yes_to_a_row_that_is_not_shown(status, cx).await;
            app.read_with(cx, |model, _| assert_eq!(model.route(), &engine_page()));
            assert_eq!(core.calls_to(Method::Post, &update_of(&nightly())), sent);
            settings.update(cx, |settings, _| {
                assert!(!settings.updates.card(CORE).is_update_sent);
                let row = ArrowEntry {
                    namespace: nightly(),
                    ..ArrowEntry::default()
                };
                settings.updates.show(CORE, Some(row));
                assert!(!settings.updates.card(CORE).is_update_sent);
            });
        }
    }

    #[gpui::test]
    async fn a_failure_after_a_yes_is_told_and_leaves_the_page_open(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx).await;
        core.route_error(Method::Post, &update_of(&stable()), 422, "no room left");
        app.update(cx, |model, cx| model.navigate(engine_page(), cx));
        let settings = core_settings(app.clone(), cx);
        settings.update(cx, |settings, cx| {
            settings.update_answered(CORE, asked(), Ok(question()), cx);
        });
        let alert = cx.update(AlertInHand::install);
        let shown = app.clone();
        let window = PageAndModals::in_a_window(cx.new(|_| Empty), shown, cx);
        press(window, CONFIRM);
        is_told_alone(&app, &alert, TITLE, "No room left.", window).await;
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
        let mut refusals = Refusals::of(&app, cx);
        refusals.is_told_alone(TITLE, "No room left.").await;
        app.read_with(refusals.window, |model, _| {
            assert_eq!(model.route(), &Route::Library);
        });
    }

    #[gpui::test]
    async fn an_update_on_its_way_is_not_offered_again_after_another_host(cx: &mut TestAppContext) {
        for has_answer in [false, true] {
            let (app, core) = with_two_versions(cx).await;
            core.route_fn(Method::Post, &update_of(&stable()), |_| pending());
            let settings = core_settings(app.clone(), cx);
            settings.update(cx, |settings, cx| {
                settings.take(UpdateStep::Update, CORE, cx);
            });
            core.wait_call(Method::Post, &update_of(&stable())).await;
            let host = app.read_with(cx, |app, _| app.services.host.clone());
            host.enter("lab");
            wait_for(&settings, cx, |settings| settings.host == "lab").await;
            let is_sent = |settings: &CoreSettings| settings.updates.card(CORE).is_update_sent;
            assert!(!settings.read_with(cx, |settings, _| is_sent(settings)));
            if has_answer {
                let shown = settings.downgrade();
                cx.update(|cx| tell(&app, &shown, CORE, asked(), Ok(StartAnswer::Sent), cx));
            }
            host.enter("local");
            wait_for(&settings, cx, |settings| settings.host == "local").await;
            let is_on_its_way = settings.read_with(cx, |settings, _| is_sent(settings));
            assert_eq!(is_on_its_way, !has_answer);
        }
    }
}
