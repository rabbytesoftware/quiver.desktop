use std::rc::Rc;

use gpui::{App, Context, Entity, WeakEntity};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::{ActionFailure, StartAnswer, StartRequest};
use quiver_state::arrow_details::tries::ClosedRun;
use quiver_state::domain::{ArrowDetail, ConnectionStatus};
use quiver_state::extensions::version_shown;
use quiver_state::i18n::en::{screens, settings as keys};
use quiver_state::i18n::{Params, Translator};
use quiver_state::queries::arrow::fetch_arrow_detail;
use quiver_state::queries::mutations::Mutations;
use quiver_state::settings::{NothingNew, QuiverPart, Release, UpdateCard, UpdateStep};
use quiver_state::Result;
use quiver_ui::ToastKind;

use super::CoreSettings;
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
            if self.updates.card_mut(part).show(entry).is_some() {
                self.read_detail(part, cx);
            }
        }
        self.read_jobs(cx);
        cx.notify();
    }

    pub(super) fn read_again_once_core_is_back(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if self.app.read(cx).services.status.status() != ConnectionStatus::Ready {
            return;
        }
        for part in QuiverPart::ALL {
            self.read_detail(part, cx);
        }
    }

    pub(super) fn read_detail(
        &mut self,
        part: QuiverPart,
        cx: &mut Context<Self>,
    ) {
        let card = self.updates.card_mut(part);
        let Some(entry) = &card.entry else {
            return self.tell_nothing_found(part, cx);
        };
        let (namespace, number) = (entry.namespace.clone(), card.reads.begin());
        let api = self.app.read(cx).services.api.clone();
        self.ask(
            async move { fetch_arrow_detail(api.as_ref(), &namespace).await },
            move |settings, detail, cx| settings.row_answered(part, number, detail, cx),
            cx,
        );
    }

    pub(super) fn row_answered(
        &mut self,
        part: QuiverPart,
        number: u64,
        detail: Result<ArrowDetail>,
        cx: &mut Context<Self>,
    ) {
        let card = self.updates.card_mut(part);
        if !card.reads.is_newest(number) {
            return;
        }
        if let Err(error) = &detail {
            log::warn!("a part of Quiver could not be read: {error}");
        }
        card.read(number, detail.ok());
        self.keep_the_run_of_the_job(part, cx);
        self.read_jobs(cx);
        self.tell_nothing_found(part, cx);
    }

    fn tell_nothing_found(
        &mut self,
        part: QuiverPart,
        cx: &mut Context<Self>,
    ) {
        if self.updates.card(part).has_found_nothing() {
            self.checked(part, Ok(None), cx);
        }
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
        self.updates.begin_check(part);
        let services = &self.app.read(cx).services;
        let mutations = Mutations::new(services.api.clone(), services.queries.clone());
        self.ask(
            async move { mutations.recheck_arrow(part.namespace()).await },
            move |settings, found, cx| {
                let found = found.map(|found| {
                    let ahead = found.available.map(Release::from);
                    ahead.filter(|release| !release.name.is_empty())
                });
                let found = found.map_err(|error| ActionFailure::from(&error));
                if found != Ok(None) {
                    return settings.checked(part, found, cx);
                }
                settings.updates.card_mut(part).found_nothing();
                settings.read_detail(part, cx);
            },
            cx,
        );
        cx.notify();
    }

    pub fn checked(
        &mut self,
        part: QuiverPart,
        found: std::result::Result<Option<Release>, ActionFailure>,
        cx: &mut Context<Self>,
    ) {
        self.updates.card_mut(part).checked(found);
        cx.notify();
        let Some(nothing_new) = self.updates.nothing_new() else {
            return;
        };
        self.app.update(cx, |app, cx| {
            let words = words_of(nothing_new, &app.translator);
            app.show_toast(ToastKind::Success, words, cx);
        });
    }

    fn update_part(
        &mut self,
        part: QuiverPart,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = &self.updates.card(part).entry else {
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
        let card = self.updates.card_mut(part);
        card.begin_update();
        let before = card.clone();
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
        if self.app.read(cx).services.host.id() != asked.request.host {
            return;
        }
        self.updates.card_mut(part).answered(&answer);
        self.read_jobs(cx);
        cx.notify();
        if UpdateCard::is_all_told(&answer) {
            return;
        }
        self.hand_over(part, asked, answer, cx);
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

fn words_of(
    nothing_new: NothingNew,
    translator: &Translator,
) -> String {
    let part = match nothing_new {
        NothingNew::InQuiver => return translator.t(keys::ENGINE_SELF_UPDATE_NOTHING_NEW),
        NothingNew::InPart(QuiverPart::Desktop) => screens::SETTINGS_ABOUT_APP,
        NothingNew::InPart(QuiverPart::Core) => screens::SETTINGS_ABOUT_CORE,
    };
    let part = Params::new().with("part", translator.t(part).as_str());
    translator.t_with(keys::ENGINE_SELF_UPDATE_PART_CURRENT, &part)
}

fn tell(
    app: &Entity<AppModel>,
    settings: &WeakEntity<CoreSettings>,
    part: QuiverPart,
    asked: Asked,
    answer: Result<StartAnswer>,
    cx: &mut App,
) {
    let settings = settings.upgrade().filter(|settings| {
        let card = settings.read(cx).updates.card(part);
        card.is_for(&asked.request.namespace)
    });
    let Some(settings) = settings else {
        return app.update(cx, |model, cx| starting::finish(model, asked, answer, cx));
    };
    settings.update(cx, |settings, cx| {
        settings.update_answered(part, asked, answer, cx);
    });
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_state::consent::ConsentQuestion;
    use quiver_state::core_api::{ApiError, Method};
    use quiver_state::settings::SettingsTab;
    use quiver_state::Error;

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
        let (app, core) = with_two_versions(cx);
        let settings = core_settings(app, cx);
        settings.update(cx, |settings, cx| {
            settings.take(UpdateStep::Update, CORE, cx);
        });
        core.wait_call(Method::Post, &update_of(&stable())).await;
        assert_eq!(core.calls_to(Method::Post, &update_of(&nightly())), 0);
    }

    #[gpui::test]
    async fn each_part_is_checked_on_its_own(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx);
        let settings = core_settings(app, cx);
        settings.update(cx, |settings, cx| {
            settings.take(UpdateStep::Check, QuiverPart::Desktop, cx);
        });
        core.wait_call(Method::Patch, &check_of(QuiverPart::Desktop))
            .await;
        assert_eq!(core.calls_to(Method::Patch, &check_of(CORE)), 0);
        settings.read_with(cx, |settings, _| {
            assert!(!settings.updates.card(CORE).is_check_sent);
        });
    }

    #[gpui::test]
    fn an_answer_the_card_tells_opens_nothing_else(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx);
        app.update(cx, |model, cx| model.navigate(engine_page(), cx));
        let settings = core_settings(app.clone(), cx);
        settings.update(cx, |settings, cx| {
            *settings.updates.card_mut(CORE) = sent_card();
            settings.update_answered(CORE, asked(), Err(Error::HostChanged), cx);
            let mut wanted = sent_card();
            wanted.answered(&Err(Error::HostChanged));
            assert_eq!(settings.updates.card(CORE), &wanted);
        });
        app.read_with(cx, |model, _| {
            assert_eq!((model.route(), model.toast()), (&engine_page(), None));
        });
    }

    #[gpui::test]
    fn only_checks_that_found_nothing_new_are_told_in_a_toast(cx: &mut TestAppContext) {
        let (app, _core) = with_two_versions(cx);
        let settings = core_settings(app.clone(), cx);
        for (parts, found, told) in [
            (vec![CORE], Ok(Some(Release::named("v99"))), None),
            (vec![CORE], Err(failure("no answer")), None),
            (vec![CORE], Ok(None), Some("Quiver Core is up to date")),
            (
                QuiverPart::ALL.to_vec(),
                Ok(None),
                Some("Quiver is up to date"),
            ),
        ] {
            settings.update(cx, |settings, cx| {
                for part in &parts {
                    settings.updates.begin_check(*part);
                }
                for part in &parts {
                    settings.checked(*part, found.clone(), cx);
                }
            });
            let toast = told.map(|words| (ToastKind::Success, words.into()));
            assert_eq!(app.read_with(cx, |model, _| model.toast()), toast);
        }
    }

    #[gpui::test]
    fn an_answer_of_another_host_is_dropped(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx);
        app.update(cx, |model, _| model.services.host.enter("home-lab"));
        let settings = core_settings(app, cx);
        settings.update(cx, |settings, cx| {
            *settings.updates.card_mut(CORE) = sent_card();
            settings.update_answered(CORE, asked(), Ok(StartAnswer::UpToDate), cx);
            assert_eq!(settings.updates.card(CORE), &sent_card());
        });
    }

    #[gpui::test]
    fn an_answer_for_a_row_that_is_not_shown_any_more_is_told_elsewhere(cx: &mut TestAppContext) {
        let (app, _core) = with_two_versions(cx);
        let settings = core_settings(app.clone(), cx);
        let before = settings.read_with(cx, |settings, _| settings.updates.clone());
        let asked = Asked {
            request: StartRequest::new("local", &nightly(), Action::Update),
            from: AskedFrom::Page(engine_page()),
        };
        let shown = settings.downgrade();
        let refused = Error::Api(ApiError::new("no room left", 422));
        cx.update(|cx| tell(&app, &shown, CORE, asked, Err(refused), cx));
        settings.read_with(cx, |settings, _| assert_eq!(settings.updates, before));
        assert!(app.read_with(cx, |model, _| model.toast()).is_some());
    }

    #[gpui::test]
    async fn a_failure_after_a_yes_shows_on_the_card_and_leaves_the_page_open(
        cx: &mut TestAppContext
    ) {
        let (app, core) = with_two_versions(cx);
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
            settings.updates.card(CORE).update_error.is_some()
        })
        .await;
        settings.read_with(window, |settings, _| {
            let refused = ActionFailure {
                status: Some(422),
                message: "no room left".into(),
            };
            assert_eq!(settings.updates.card(CORE).update_error, Some(refused));
        });
        app.read_with(window, |model, _| {
            assert_eq!(model.route(), &engine_page());
            assert!(!model.modals.is_open(CONSENT_MODAL));
        });
    }

    #[gpui::test]
    async fn what_core_refused_is_told_when_the_settings_are_closed(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx);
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
