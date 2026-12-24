use std::rc::Rc;

use gpui::{App, Context, Entity, WeakEntity};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::{ActionFailure, StartAnswer, StartRequest};
use quiver_state::extensions::version_shown;
use quiver_state::i18n::en::{screens, settings as keys};
use quiver_state::i18n::{Params, Translator};
use quiver_state::queries::arrow::fetch_arrow_detail;
use quiver_state::queries::mutations::Mutations;
use quiver_state::settings::{LastJob, NothingNew, QuiverPart, UpdateCard, UpdateStep};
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
            if let Some(namespace) = self.updates.card_mut(part).show(entry) {
                self.read_last_run(part, namespace, cx);
            }
        }
        self.read_jobs(cx);
        cx.notify();
    }

    pub(super) fn read_jobs(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let app = self.app.read(cx);
        let downloads = &app.services.downloads;
        let mut has_changed = false;
        for part in QuiverPart::ALL {
            let card = self.updates.card_mut(part);
            let last_job = downloads.read(&self.host, |downloads| {
                card.newest_job(downloads, &app.translator)
            });
            has_changed |= last_job != card.last_job;
            card.last_job = last_job;
        }
        if has_changed {
            cx.notify();
        }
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
            move |settings, detail, cx| {
                if let Ok(detail) = detail {
                    settings.updates.card_mut(part).last_run = detail.last_return;
                    settings.read_jobs(cx);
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
        self.updates.begin_check(part);
        let services = &self.app.read(cx).services;
        let mutations = Mutations::new(services.api.clone(), services.queries.clone());
        self.ask(
            async move { mutations.recheck_arrow(part.namespace()).await },
            move |settings, found, cx| {
                let found = found.map(|found| {
                    let ahead = found.available.map(|version| version.reference);
                    ahead.filter(|reference| !reference.is_empty())
                });
                let found = found.map_err(|error| ActionFailure::from(&error));
                settings.checked(part, found, cx);
            },
            cx,
        );
        cx.notify();
    }

    pub fn checked(
        &mut self,
        part: QuiverPart,
        found: std::result::Result<Option<String>, ActionFailure>,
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
        self.forget_failed_job(part, cx);
        self.updates.card_mut(part).begin_update();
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

    fn forget_failed_job(
        &mut self,
        part: QuiverPart,
        cx: &App,
    ) {
        let card = self.updates.card_mut(part);
        if let LastJob::Failed { id, .. } = std::mem::take(&mut card.last_job) {
            let downloads = &self.app.read(cx).services.downloads;
            downloads.close_failure(&self.host, &id);
        }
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
    let Some(settings) = settings.upgrade() else {
        return app.update(cx, |model, cx| starting::finish(model, asked, answer, cx));
    };
    settings.update(cx, |settings, cx| {
        settings.update_answered(part, asked, answer, cx);
    });
}

#[cfg(test)]
mod tests {
    use std::future::pending;

    use gpui::TestAppContext;
    use quiver_state::consent::ConsentQuestion;
    use quiver_state::core_api::Method;
    use quiver_state::domain::{
        DownloadFailure, DownloadJob, DownloadQueue, DownloadStage, DownloadVerb,
    };
    use quiver_state::settings::SettingsTab;
    use quiver_state::Error;

    use super::*;
    use crate::model::Route;
    use crate::views::consent::{CONFIRM, CONSENT_MODAL};
    use crate::views::settings::core::testing::{
        check_of, core_settings, failure, nightly, stable, update_of, with_two_versions,
    };
    use crate::views::starting::testing::{core_app, press, wait_for, ModalsOf, GAME};

    const CORE: QuiverPart = QuiverPart::Core;
    const HOST: &str = "local";
    const WRONG: &str = "a file is not the one the manifest names";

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

    fn queue_of(jobs: &[(&str, &str, DownloadStage)]) -> DownloadQueue {
        let jobs = jobs.iter().map(|(id, namespace, stage)| DownloadJob {
            id: (*id).into(),
            namespace: (*namespace).into(),
            verb: DownloadVerb::Update,
            target_ref: "v99".into(),
            stage: *stage,
            queued_at: (*id).into(),
            failure: (*stage == DownloadStage::Failed).then(|| DownloadFailure {
                code: "checksum_mismatch".into(),
                message: WRONG.into(),
                detail: None,
            }),
            ..DownloadJob::default()
        });
        DownloadQueue {
            paused: false,
            jobs: jobs.collect(),
        }
    }

    fn problem(settings: &CoreSettings) -> Option<String> {
        settings.updates.card(CORE).rows().unwrap().problem
    }

    #[gpui::test]
    async fn an_update_whose_job_failed_says_why_until_the_next_one_begins(
        cx: &mut TestAppContext
    ) {
        use DownloadStage::{Failed, Queued};
        let (app, core) = with_two_versions(cx);
        core.route_fn(Method::Post, &update_of(&stable()), |_| pending());
        let settings = core_settings(app.clone(), cx);
        let downloads = app.read_with(cx, |app, _| app.services.downloads.clone());
        let ours = stable();
        downloads.set_queue(HOST, queue_of(&[("1", GAME, Failed), ("2", &ours, Failed)]));
        wait_for(&settings, cx, |settings| problem(settings).is_some()).await;
        assert_eq!(settings.read_with(cx, |it, _| problem(it)).unwrap(), WRONG);

        settings.update(cx, |settings, cx| {
            settings.take(UpdateStep::Update, CORE, cx);
            assert_eq!(problem(settings), None);
            settings.read_jobs(cx);
            settings
                .updates
                .card_mut(CORE)
                .answered(&Ok(StartAnswer::Sent));
            assert_eq!(problem(settings), None, "before the new job is known");
        });
        downloads.set_queue(
            HOST,
            queue_of(&[("2", &ours, Failed), ("3", &ours, Queued)]),
        );
        downloads.set_queue(
            HOST,
            queue_of(&[("2", &ours, Failed), ("3", &ours, Failed)]),
        );
        wait_for(&settings, cx, |settings| problem(settings).is_some()).await;
    }

    #[gpui::test]
    async fn the_failed_job_of_one_host_is_not_told_on_another(cx: &mut TestAppContext) {
        let (app, _core) = with_two_versions(cx);
        let settings = core_settings(app.clone(), cx);
        let (downloads, host) = app.read_with(cx, |app, _| {
            (app.services.downloads.clone(), app.services.host.clone())
        });
        let failed = queue_of(&[("1", &stable(), DownloadStage::Failed)]);
        downloads.set_queue(HOST, failed);
        wait_for(&settings, cx, |settings| problem(settings).is_some()).await;
        host.enter("lab");
        wait_for(&settings, cx, |settings| settings.host == "lab").await;
        assert_eq!(settings.read_with(cx, |it, _| problem(it)), None);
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
            (vec![CORE], Ok(Some("v99".to_owned())), None),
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
