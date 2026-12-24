use gpui::prelude::*;
use gpui::{AnyElement, Context, Hsla};
use quiver_state::downloads::{DownloadCard, JobButton};
use quiver_state::i18n::en::arrow_page::downloads as text;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    tooltip, BannerRole, Button, ButtonSize, ButtonTone, Icon, IconButton, IconButtonLook, IconName,
};

use crate::views::downloads::DownloadsView;

const CANCEL: &str = "downloads.cancel";

pub(super) fn banner_button(
    card: &DownloadCard,
    button: JobButton,
    ink: Hsla,
    height: f32,
    view: &DownloadsView,
    cx: &Context<DownloadsView>,
) -> AnyElement {
    let (id, icon) = match button {
        JobButton::Pause => ("downloads.pause", IconName::PauseFill),
        JobButton::Resume => ("downloads.resume", IconName::PlayFill),
        JobButton::DownloadNow => ("downloads.now", IconName::ArrowLineDown),
        JobButton::Cancel => return cancel(card, ink, height, view, cx),
    };
    let label = view.app.read(cx).t(button.label());
    let job = card.job_id.clone();
    Button::new(id)
        .tone(ButtonTone::Banner(BannerRole::Main, ink))
        .size(ButtonSize::Large)
        .height(height)
        .child(Icon::new(icon))
        .label(label.clone())
        .child(probe(id, Kind::Button, label, true, ""))
        .on_click(cx.listener(move |view, _, _, cx| view.press(job.clone(), button, cx)))
        .into_any_element()
}

fn cancel(
    card: &DownloadCard,
    ink: Hsla,
    height: f32,
    view: &DownloadsView,
    cx: &Context<DownloadsView>,
) -> AnyElement {
    let label = view.app.read(cx).t(text::CANCEL_DOWNLOAD);
    let job = card.job_id.clone();
    IconButton::new(CANCEL, IconName::X)
        .look(IconButtonLook::Banner(BannerRole::Other, ink))
        .height(height)
        .tooltip(tooltip(label.clone()))
        .child(probe(CANCEL, Kind::Button, label, true, ""))
        .on_click(cx.listener(move |view, _, _, cx| {
            view.press(job.clone(), JobButton::Cancel, cx);
        }))
        .into_any_element()
}
