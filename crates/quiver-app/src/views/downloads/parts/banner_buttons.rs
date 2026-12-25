use gpui::prelude::*;
use gpui::{div, AnyElement, Context, SharedString};
use quiver_state::downloads::{DownloadCard, JobButton};
use quiver_state::i18n::en::arrow_page::downloads as text;
use quiver_ui::{BannerRole, IconName};

use crate::views::banner_controls::BannerControls;
use crate::views::downloads::DownloadsView;

pub(super) fn banner_button(
    card: &DownloadCard,
    button: JobButton,
    controls: BannerControls,
    view: &DownloadsView,
    cx: &Context<DownloadsView>,
) -> AnyElement {
    let app = view.app.read(cx);
    let job = card.job_id.clone();
    let of_the_job = div().id(SharedString::from(job.clone())).flex().min_w_0();
    let press = cx.listener(move |view: &mut DownloadsView, _, _, cx| {
        view.press(job.clone(), button, cx);
    });
    let (id, icon) = match button {
        JobButton::Pause => ("downloads.pause", IconName::PauseFill),
        JobButton::Resume => ("downloads.resume", IconName::PlayFill),
        JobButton::DownloadNow => ("downloads.now", IconName::ArrowLineDown),
        JobButton::Cancel => {
            let label = app.t(text::CANCEL_DOWNLOAD);
            let cancel = controls.icon_only("downloads.cancel", IconName::X, label);
            return of_the_job.child(cancel.on_click(press)).into_any_element();
        }
    };
    let button = controls
        .labelled(id, BannerRole::Main, Some(icon), app.t(button.label()))
        .on_click(press);
    of_the_job.child(button).into_any_element()
}
