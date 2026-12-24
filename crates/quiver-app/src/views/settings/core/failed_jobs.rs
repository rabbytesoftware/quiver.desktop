use std::collections::BTreeMap;

use gpui::{App, Context};
use quiver_state::settings::{NewestJob, QuiverPart};

use super::CoreSettings;

impl CoreSettings {
    pub(super) fn read_jobs(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        for part in QuiverPart::ALL {
            self.read_job_of(part, cx);
        }
    }

    pub(super) fn keep_the_run_of_the_job(
        &self,
        part: QuiverPart,
        cx: &App,
    ) {
        let card = self.updates.card(part);
        let (Some(entry), Some(last)) = (&card.entry, &card.last_run) else {
            return;
        };
        let failed = card.newest_job.failed_update();
        if let Some(failed) = failed.filter(|failed| last.is_of(&failed.job)) {
            let runs = BTreeMap::from([(entry.namespace.clone(), last.clone())]);
            let downloads = &self.app.read(cx).services.downloads;
            downloads.add_last_returns(&self.host, &failed.job, runs);
        }
    }

    fn read_job_of(
        &mut self,
        part: QuiverPart,
        cx: &mut Context<Self>,
    ) {
        let app = self.app.read(cx);
        let entries = app.services.arrows.entries();
        let card = self.updates.card_mut(part);
        let newest = app.services.downloads.read(&self.host, |downloads| {
            card.newest_job_in(downloads, &entries, &app.translator)
        });
        if newest == card.newest_job {
            return;
        }
        let job_of = |newest: &NewestJob| newest.failed_update().map(|failed| failed.job.clone());
        let (before, now) = (job_of(&card.newest_job), job_of(&newest));
        card.newest_job = newest;
        let entry = card
            .entry
            .as_ref()
            .filter(|_| now.is_some() && now != before);
        if let Some(entry) = entry {
            let namespace = entry.namespace.clone();
            self.read_detail(part, namespace, cx);
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Entity, TestAppContext};
    use quiver_state::core_api::Method;
    use quiver_state::domain::{
        DownloadFailure, DownloadJob, DownloadQueue, DownloadStage, DownloadVerb,
    };
    use quiver_state::downloads::HostDownloads;
    use quiver_state::settings::UpdateStep;

    use super::*;
    use crate::model::AppModel;
    use crate::views::consent::{CANCEL, CONSENT_MODAL};
    use crate::views::settings::core::testing::{
        core_settings, fail_a_step, stable, update_of, want_consent, with_two_versions,
    };
    use crate::views::starting::testing::{press, wait_for, ModalsOf, GAME};

    const CORE: QuiverPart = QuiverPart::Core;
    const HOST: &str = "local";
    const WRONG: &str = "a file is not the one the manifest names";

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

    async fn after_a_failed_job(
        app: &Entity<AppModel>,
        cx: &mut TestAppContext,
    ) -> Entity<CoreSettings> {
        use DownloadStage::Failed;
        let settings = core_settings(app.clone(), cx);
        let jobs = queue_of(&[("1", GAME, Failed), ("2", &stable(), Failed)]);
        app.read_with(cx, |app, _| app.services.downloads.set_queue(HOST, jobs));
        wait_for(&settings, cx, |settings| problem(settings).is_some()).await;
        settings
    }

    fn update(
        settings: &Entity<CoreSettings>,
        cx: &mut TestAppContext,
    ) {
        settings.update(cx, |settings, cx| {
            settings.take(UpdateStep::Update, CORE, cx);
            assert_eq!(problem(settings), None, "while it is asked for");
        });
    }

    fn has_closed_the_failure(
        app: &Entity<AppModel>,
        cx: &TestAppContext,
    ) -> bool {
        app.read_with(cx, |app, _| {
            let of_core = |all: &HostDownloads| all.failed_job(&stable()).is_none();
            app.services.downloads.read(HOST, of_core)
        })
    }

    fn is_answered(settings: &CoreSettings) -> bool {
        !settings.updates.card(CORE).is_update_sent
    }

    #[gpui::test]
    async fn the_failure_of_a_job_is_closed_when_core_has_taken_the_next_update(
        cx: &mut TestAppContext
    ) {
        let (app, core) = with_two_versions(cx);
        core.route_status(Method::Post, &update_of(&stable()), 202, None);
        let settings = after_a_failed_job(&app, cx).await;
        assert_eq!(settings.read_with(cx, |it, _| problem(it)).unwrap(), WRONG);
        update(&settings, cx);
        wait_for(&settings, cx, is_answered).await;
        assert_eq!(settings.read_with(cx, |it, _| problem(it)), None);
        assert!(has_closed_the_failure(&app, cx));

        let ours = stable();
        let again = queue_of(&[
            ("2", &ours, DownloadStage::Failed),
            ("3", &ours, DownloadStage::Failed),
        ]);
        app.read_with(cx, |app, _| app.services.downloads.set_queue(HOST, again));
        wait_for(&settings, cx, |settings| problem(settings).is_some()).await;
    }

    #[gpui::test]
    async fn a_job_that_fails_at_a_step_reads_its_run_and_takes_it_along(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx);
        let settings = core_settings(app.clone(), cx);
        wait_for(&settings, cx, |settings| {
            settings.updates.card(CORE).row.is_some()
        })
        .await;
        let error = "exit status 1";
        fail_a_step(&core, &stable(), "2", error);
        core.route_status(Method::Post, &update_of(&stable()), 202, None);
        let jobs = queue_of(&[("2", &stable(), DownloadStage::Failed)]);
        app.read_with(cx, |app, _| {
            let mut jobs = jobs;
            jobs.jobs[0].failure.as_mut().unwrap().code = "step_failed".into();
            app.services.downloads.set_queue(HOST, jobs);
        });
        let says = |settings: &CoreSettings| problem(settings).as_deref() == Some(error);
        wait_for(&settings, cx, says).await;

        update(&settings, cx);
        wait_for(&settings, cx, is_answered).await;
        settings.read_with(cx, |settings, _| {
            assert!(settings.updates.card(CORE).last_run.is_some());
            assert_eq!(problem(settings), None);
        });
    }

    #[gpui::test]
    async fn the_failure_of_a_job_is_back_when_the_consent_is_refused(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx);
        want_consent(&core, &stable());
        let settings = after_a_failed_job(&app, cx).await;
        update(&settings, cx);
        wait_for(&app, cx, |app| app.modals.is_open(CONSENT_MODAL)).await;
        let shown = app.clone();
        let (_, window) = cx.add_window_view(move |_, _| ModalsOf(shown));
        window.run_until_parked();
        press(window, CANCEL);
        assert!(!app.read_with(window, |app, _| app.modals.is_open(CONSENT_MODAL)));
        assert_eq!(
            settings.read_with(window, |it, _| problem(it)).unwrap(),
            WRONG
        );
        assert!(!has_closed_the_failure(&app, window));
        assert_eq!(core.calls_to(Method::Post, &update_of(&stable())), 0);
    }

    #[gpui::test]
    async fn the_failure_of_a_job_stays_behind_a_request_that_was_not_sent(
        cx: &mut TestAppContext
    ) {
        let (app, core) = with_two_versions(cx);
        core.route_error(Method::Post, &update_of(&stable()), 502, "no answer");
        let settings = after_a_failed_job(&app, cx).await;
        update(&settings, cx);
        wait_for(&settings, cx, is_answered).await;
        assert_eq!(
            settings.read_with(cx, |it, _| problem(it)).unwrap(),
            "no answer"
        );
        assert!(!has_closed_the_failure(&app, cx));
        settings.update(cx, |settings, _| {
            settings.updates.begin_check(CORE);
            assert_eq!(problem(settings).unwrap(), WRONG);
        });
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
}
