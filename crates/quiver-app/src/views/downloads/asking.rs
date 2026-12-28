use std::future::Future;

use gpui::Context;
use quiver_state::downloads::{DownloadActions, DropTarget, HostDownloads, JobButton};
use quiver_state::i18n::en::arrow_page::downloads;
use quiver_state::i18n::{Key, Params};
use quiver_state::queries::DownloadMutations;
use quiver_state::refused::RefusedPress;
use quiver_state::Result;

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
        self.app.update(cx, |app, cx| {
            let title = title_of_job(app, &job_id, downloads::NOT_MOVED);
            let request =
                |queue: DownloadActions| async move { queue.drop_card(&job_id, &target).await };
            ask(app, title, request, cx);
        });
    }

    pub(super) fn clear_finished(
        &self,
        cx: &mut Context<Self>,
    ) {
        self.app.update(cx, |app, cx| {
            let title = app.t(downloads::NOT_CLEARED);
            let request = |queue: DownloadActions| async move { queue.clear_finished().await };
            ask(app, title, request, cx);
        });
    }
}

fn title_of_job(
    app: &AppModel,
    job_id: &str,
    failed: Key,
) -> String {
    let services = &app.services;
    let of_the_job =
        |all: &HostDownloads| all.name_of_job(job_id, |row| services.arrows.entry(row));
    let name = services.downloads.read(&services.host.id(), of_the_job);
    let named = Params::new().with("name", name.unwrap_or_default());
    app.translator.t_with(failed, &named)
}

fn queue_of(app: &AppModel) -> DownloadActions {
    let services = &app.services;
    let queue = DownloadMutations::new(services.api.clone(), services.host.clone());
    DownloadActions::new(services.downloads.clone(), queue)
}

fn ask<F>(
    app: &AppModel,
    title: String,
    request: impl FnOnce(DownloadActions) -> F,
    cx: &mut Context<AppModel>,
) where
    F: Future<Output = Result<()>> + Send + 'static,
{
    let (request, handle) = (request(queue_of(app)), app.handle().clone());
    spawn_action(cx, &handle, request, |model, answer, cx| {
        if let Err(error) = answer {
            let press = RefusedPress::of(title, &error, &model.translator);
            model.refuse(press, cx);
        }
    });
}

pub fn press_job(
    app: &AppModel,
    job_id: String,
    button: JobButton,
    cx: &mut Context<AppModel>,
) {
    let title = title_of_job(app, &job_id, button.failed());
    let request = |queue: DownloadActions| async move { queue.press(&job_id, button).await };
    ask(app, title, request, cx);
}

pub fn close_failed_job(
    app: &AppModel,
    job_id: &str,
) {
    queue_of(app).close_failure(job_id);
}
