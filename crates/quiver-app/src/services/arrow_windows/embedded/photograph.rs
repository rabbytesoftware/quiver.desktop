use std::sync::Arc;
use std::time::Duration;

use webkit2gtk::{SnapshotOptions, SnapshotRegion, WebViewExt as _};
use wry::{WebView, WebViewExtUnix as _};

use super::thread_gtk::with_pages;
use crate::services::arrow_windows::cover;

const FRAMES_UNDER_THE_PAGE: Duration = Duration::from_millis(48);

pub(super) fn photograph_then_hide(
    (id, turn): (u64, u64),
    view: &WebView,
) {
    view.webview().snapshot(
        SnapshotRegion::Visible,
        SnapshotOptions::NONE,
        None::<&gtk::gio::Cancellable>,
        move |shot| {
            let Some(image) = shot.ok().and_then(|shot| cover::from_cairo(&shot)) else {
                with_pages(|pages| pages.hide_after_photograph(id, turn));
                return;
            };
            with_pages(|pages| {
                if pages.is_at(id, turn) {
                    cover::publish(Some(Arc::new(image)));
                }
            });
            gtk::glib::timeout_add_local_once(FRAMES_UNDER_THE_PAGE, move || {
                with_pages(|pages| pages.hide_after_photograph(id, turn));
            });
        },
    );
}
