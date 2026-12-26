use gpui::Context;
use quiver_state::settings::QuiverPart;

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

    fn read_job_of(
        &mut self,
        part: QuiverPart,
        cx: &mut Context<Self>,
    ) {
        let services = &self.app.read(cx).services;
        let translator = self.app.read(cx).translator;
        let card = self.updates.card_mut(part);
        let before = card.clone();
        let namespace = card.entry.as_ref().map(|entry| entry.namespace.as_str());
        let tries = services.starts.tries();
        let closed = tries.closed_runs_of(&self.host, namespace.unwrap_or_default());
        let name_of = |row: &str| services.arrows.entry(row).map(|entry| entry.name);
        services.downloads.store().read(|hosts| {
            card.hear(hosts.get(&self.host), &closed, name_of, &translator);
        });
        if *card == before {
            return;
        }
        if card.has_failed_since(&before) {
            self.read_detail(part, cx);
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Entity, TestAppContext};
    use quiver_state::core_api::Method;
    use quiver_state::domain::{
        ArrowDetail, ConnectionStatus, DownloadFailure, DownloadJob, DownloadQueue, DownloadStage,
        DownloadVerb,
    };
    use quiver_state::downloads::HostDownloads;
    use quiver_state::settings::{AvailableVersion, UpdateStep};
    use serde_json::{json, Value};

    use super::*;
    use crate::model::AppModel;
    use crate::views::consent::{CANCEL, CONSENT_MODAL};
    use crate::views::settings::core::testing::{
        check_of, core_settings, detail_path, fail_a_step, install_a_build, stable, update_of,
        want_consent, with_two_versions, with_two_versions_followed,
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
            queued_at: format!("2026-12-24T10:0{id}:00Z"),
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
        let (app, core) = with_two_versions(cx).await;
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

    fn fail_a_job(
        app: &Entity<AppModel>,
        code: &str,
        detail: Option<Value>,
        cx: &TestAppContext,
    ) {
        let mut jobs = queue_of(&[("2", &stable(), DownloadStage::Failed)]);
        jobs.jobs[0].failure = Some(DownloadFailure {
            code: code.into(),
            message: WRONG.into(),
            detail,
        });
        app.read_with(cx, |app, _| app.services.downloads.set_queue(HOST, jobs));
    }

    #[gpui::test]
    async fn a_job_that_fails_at_a_step_reads_its_run_and_takes_it_along(cx: &mut TestAppContext) {
        let (app, core, _listeners) = with_two_versions_followed(cx).await;
        let settings = core_settings(app.clone(), cx);
        let error = "exit status 1";
        fail_a_step(&core, &stable(), "2", error);
        core.route_status(Method::Post, &update_of(&stable()), 202, None);
        fail_a_job(&app, "step_failed", None, cx);
        let says = |settings: &CoreSettings| problem(settings).as_deref() == Some(error);
        wait_for(&settings, cx, says).await;
        wait_for(&settings, cx, |settings| {
            settings.updates.card(CORE).last_run().is_some()
        })
        .await;

        update(&settings, cx);
        wait_for(&settings, cx, is_answered).await;
        settings.read_with(cx, |settings, _| {
            assert!(settings.updates.card(CORE).last_run().is_some());
            assert_eq!(problem(settings), None);
        });
    }

    #[gpui::test]
    async fn a_dependency_that_failed_is_told_with_the_reason_its_own_run_gives(
        cx: &mut TestAppContext
    ) {
        const JAVA: &str = "github.com/acme/java@21";
        let (app, core, _listeners) = with_two_versions_followed(cx).await;
        let settings = core_settings(app.clone(), cx);
        fail_a_step(&core, JAVA, "2", "no space left");
        let detail = Some(json!({"namespaces": [JAVA]}));
        fail_a_job(&app, "dependency_failed", detail, cx);
        let expected = format!("{JAVA} couldn't be installed: no space left");
        let says = |settings: &CoreSettings| problem(settings).as_ref() == Some(&expected);
        wait_for(&settings, cx, says).await;
    }

    #[gpui::test]
    async fn the_failure_of_a_job_is_back_when_the_consent_is_refused(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx).await;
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
        let (app, core) = with_two_versions(cx).await;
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
        let (app, _core) = with_two_versions(cx).await;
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

    fn commit_of(settings: &CoreSettings) -> Option<String> {
        let row = settings.updates.card(CORE).reads.row();
        row.map(|row| row.commit.clone())
    }

    #[gpui::test]
    async fn an_older_run_is_not_told_under_an_update_core_has_taken(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx).await;
        fail_a_step(&core, &stable(), "1", "exit status 1");
        core.route_status(Method::Post, &update_of(&stable()), 202, None);
        let settings = core_settings(app, cx);
        wait_for(&settings, cx, |settings| problem(settings).is_some()).await;
        update(&settings, cx);
        wait_for(&settings, cx, is_answered).await;
        assert_eq!(settings.read_with(cx, |it, _| problem(it)), None);
    }

    #[gpui::test]
    async fn a_row_that_could_not_be_read_is_read_once_core_is_back(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx).await;
        core.route_error(Method::Get, &detail_path(&stable()), 502, "no answer");
        let settings = core_settings(app.clone(), cx);
        wait_for(&settings, cx, |settings| {
            settings.updates.card(CORE).reads.has_failed()
        })
        .await;
        install_a_build(&core, &stable(), "b2");
        let last = settings.update(cx, |settings, _| {
            settings.updates.card_mut(CORE).reads.begin()
        });
        app.read_with(cx, |app, _| {
            app.services
                .status
                .set_status(ConnectionStatus::Disconnected);
            app.services.status.set_status(ConnectionStatus::Ready);
        });
        cx.run_until_parked();
        settings.read_with(cx, |settings, _| {
            let reads = &settings.updates.card(CORE).reads;
            assert!(!reads.is_newest(last), "the row is asked for again");
        });
        wait_for(&settings, cx, |it| commit_of(it).as_deref() == Some("b2")).await;
    }

    #[gpui::test]
    async fn a_check_that_finds_nothing_reads_the_row_before_it_says_so(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx).await;
        install_a_build(&core, &stable(), "a1");
        let settings = after_a_failed_job(&app, cx).await;
        wait_for(&settings, cx, |it| commit_of(it).as_deref() == Some("a1")).await;
        install_a_build(&core, &stable(), "b2");
        core.route(Method::Patch, &check_of(CORE), json!({}));
        settings.update(cx, |settings, cx| {
            settings.take(UpdateStep::Check, CORE, cx);
        });
        let is_checked = |settings: &CoreSettings| !settings.updates.card(CORE).is_check_sent;
        wait_for(&settings, cx, is_checked).await;
        settings.read_with(cx, |settings, _| {
            let rows = settings.updates.card(CORE).rows().unwrap();
            assert_eq!(
                (rows.available, rows.problem),
                (AvailableVersion::UpToDate, None)
            );
        });
        let toast = app.read_with(cx, |app, _| app.toast());
        assert_eq!(toast.unwrap().1.as_ref(), "Quiver Core is up to date");
    }

    fn row_at(commit: &str) -> ArrowDetail {
        ArrowDetail {
            installed_commit: commit.into(),
            ..ArrowDetail::default()
        }
    }

    #[gpui::test]
    async fn an_answer_from_an_earlier_visit_of_the_host_is_dropped(cx: &mut TestAppContext) {
        let (app, _core) = with_two_versions(cx).await;
        let settings = core_settings(app.clone(), cx);
        let host = app.read_with(cx, |app, _| app.services.host.clone());
        for id in ["lab", HOST] {
            host.enter(id);
            wait_for(&settings, cx, |settings| settings.host == id).await;
        }
        let first_of_all = 1;
        settings.update(cx, |settings, cx| {
            settings.row_answered(CORE, first_of_all, Ok(row_at("old")), cx);
        });
        let commit = settings.read_with(cx, |settings, _| commit_of(settings));
        assert_ne!(commit.as_deref(), Some("old"));
    }

    #[gpui::test]
    async fn nothing_new_is_told_only_when_the_newest_read_is_there(cx: &mut TestAppContext) {
        let (app, _core) = with_two_versions(cx).await;
        let settings = core_settings(app.clone(), cx);
        settings.update(cx, |settings, cx| {
            settings.updates.begin_check(CORE);
            let card = settings.updates.card_mut(CORE);
            card.found_nothing();
            let [older, newest] = [(); 2].map(|()| card.reads.begin());
            for (number, is_waiting) in [(older, true), (newest, false)] {
                settings.row_answered(CORE, number, Ok(row_at("a1")), cx);
                assert_eq!(settings.updates.card(CORE).is_check_sent, is_waiting);
            }
        });
        assert!(app.read_with(cx, |app, _| app.toast()).is_some());
    }
}
