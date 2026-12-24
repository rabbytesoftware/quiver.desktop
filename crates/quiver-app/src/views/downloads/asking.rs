use std::future::Future;

use gpui::Context;
use quiver_state::downloads::{DownloadActions, DropTarget, JobButton};
use quiver_state::queries::DownloadMutations;
use quiver_state::{Error, Result};
use quiver_ui::ToastKind;

use super::DownloadsView;
use crate::bridge::spawn_action;
use crate::model::AppModel;

impl DownloadsView {
    pub(super) fn press(
        &self,
        job_id: String,
        button: JobButton,
        cx: &mut Context<Self>,
    ) {
        self.app
            .update(cx, |app, cx| press_job(app, job_id, button, cx));
    }

    pub(super) fn move_job(
        &self,
        job_id: String,
        target: DropTarget,
        cx: &mut Context<Self>,
    ) {
        self.ask(cx, |queue| async move {
            queue.drop_card(&job_id, &target).await
        });
    }

    pub(super) fn clear_finished(
        &self,
        cx: &mut Context<Self>,
    ) {
        self.ask(cx, |queue| async move { queue.clear_finished().await });
    }

    fn ask<F>(
        &self,
        cx: &mut Context<Self>,
        request: impl FnOnce(DownloadActions) -> F,
    ) where
        F: Future<Output = Result<()>> + Send + 'static,
    {
        self.app.update(cx, |app, cx| ask(app, request, cx));
    }
}

fn queue_of(app: &AppModel) -> DownloadActions {
    let services = &app.services;
    let queue = DownloadMutations::new(services.api.clone(), services.host.clone());
    DownloadActions::new(services.downloads.clone(), queue)
}

fn ask<F>(
    app: &AppModel,
    request: impl FnOnce(DownloadActions) -> F,
    cx: &mut Context<AppModel>,
) where
    F: Future<Output = Result<()>> + Send + 'static,
{
    let (request, handle) = (request(queue_of(app)), app.handle().clone());
    spawn_action(cx, &handle, request, tell_refusal);
}

pub fn press_job(
    app: &AppModel,
    job_id: String,
    button: JobButton,
    cx: &mut Context<AppModel>,
) {
    ask(
        app,
        |queue| async move { queue.press(&job_id, button).await },
        cx,
    );
}

pub fn close_failed_job(
    app: &AppModel,
    job_id: &str,
) {
    queue_of(app).close_failure(job_id);
}

fn tell_refusal(
    app: &mut AppModel,
    answer: Result<()>,
    cx: &mut Context<AppModel>,
) {
    match answer {
        Ok(()) | Err(Error::HostChanged) => {}
        Err(refused) => app.show_toast(ToastKind::Error, refused.to_string(), cx),
    }
}
