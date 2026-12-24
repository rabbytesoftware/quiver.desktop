use gpui::{App, Context};
use quiver_state::settings::{LastJob, QuiverPart};

use super::CoreSettings;

impl CoreSettings {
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

    pub(super) fn forget_failed_job(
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
}

#[cfg(test)]
mod tests {
    use std::future::pending;

    use gpui::TestAppContext;
    use quiver_state::arrow_details::invoke::StartAnswer;
    use quiver_state::core_api::Method;
    use quiver_state::domain::{
        DownloadFailure, DownloadJob, DownloadQueue, DownloadStage, DownloadVerb,
    };
    use quiver_state::settings::UpdateStep;

    use super::*;
    use crate::views::settings::core::testing::{
        core_settings, stable, update_of, with_two_versions,
    };
    use crate::views::starting::testing::{wait_for, GAME};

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
}
