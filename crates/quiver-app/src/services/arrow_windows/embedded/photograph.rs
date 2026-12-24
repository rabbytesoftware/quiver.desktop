use std::sync::Arc;
use std::time::Duration;

use gpui::RenderImage;
use webkit2gtk::{SnapshotOptions, SnapshotRegion, WebViewExt as _};
use wry::{WebView, WebViewExtUnix as _};

use super::thread::with_pages;
use crate::services::arrow_windows::cover;

const FRAMES_UNDER_THE_PAGE: Duration = Duration::from_millis(48);

pub(super) fn photograph_then_hide(
    id: u64,
    turn: u64,
    view: &WebView,
) {
    view.webview().snapshot(
        SnapshotRegion::Visible,
        SnapshotOptions::NONE,
        None::<&gtk::gio::Cancellable>,
        move |shot| match shot.ok().and_then(|shot| cover::from_cairo(&shot)) {
            Some(image) => cover_with(image, id, turn),
            None => hide(id, turn),
        },
    );
}

fn cover_with(
    image: RenderImage,
    id: u64,
    turn: u64,
) {
    with_pages(|pages| {
        if pages.at_turn(id, turn).is_some() {
            cover::publish(Some(Arc::new(image)));
        }
    });
    gtk::glib::timeout_add_local_once(FRAMES_UNDER_THE_PAGE, move || hide(id, turn));
}

fn hide(
    id: u64,
    turn: u64,
) {
    with_pages(|pages| {
        if let Some(open) = pages.at_turn(id, turn) {
            open.page.native().hide();
        }
    });
}
