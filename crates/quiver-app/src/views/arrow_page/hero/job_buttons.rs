use gpui::prelude::*;
use gpui::{AnyElement, Context};
use quiver_state::arrow_details::banner::ProgressBlock;
use quiver_state::downloads::JobButton;
use quiver_state::i18n::en::arrow_page::downloads as text;
use quiver_ui::IconName;

use crate::views::arrow_page::ArrowPageView;
use crate::views::banner_controls::BannerControls;
use crate::views::downloads::press_job;

fn face(button: JobButton) -> (&'static str, IconName) {
    match button {
        JobButton::Pause => ("arrow.job.pause", IconName::PauseFill),
        JobButton::Resume => ("arrow.job.resume", IconName::PlayFill),
        JobButton::DownloadNow => ("arrow.job.now", IconName::ArrowLineDown),
        JobButton::Cancel => ("arrow.job.cancel", IconName::X),
    }
}

pub(super) fn job_buttons(
    view: &ArrowPageView,
    block: &ProgressBlock,
    controls: BannerControls,
    cx: &mut Context<ArrowPageView>,
) -> Vec<AnyElement> {
    let Some(job) = &block.job_id else {
        return Vec::new();
    };
    let app = view.app.read(cx);
    let buttons = block.buttons.iter().map(|button| {
        let label = match button {
            JobButton::Cancel => app.t(text::CANCEL_DOWNLOAD),
            _ => app.t(button.label()),
        };
        let (id, icon) = face(*button);
        let (job, button) = (job.clone(), *button);
        controls
            .icon_only(id, icon, label)
            .on_click(cx.listener(move |view, _, _, cx| {
                view.app
                    .update(cx, |app, cx| press_job(app, job.clone(), button, cx));
            }))
            .into_any_element()
    });
    buttons.collect()
}
