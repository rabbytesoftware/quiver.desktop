use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use gtk::glib;
use webkit2gtk::{
    Download, DownloadError, DownloadExt as _, URIRequestExt as _, WebContextExt as _,
    WebViewExt as _,
};
use wry::{WebView, WebViewExtUnix as _};

use crate::services::arrow_windows::embedded::page::{DownloadDesk, EndedDownload, SuggestedName};

type Ended = Rc<Cell<bool>>;

pub(super) fn hear_downloads(
    view: &WebView,
    desk: DownloadDesk,
) -> Result<(), String> {
    let context = view
        .webview()
        .context()
        .ok_or("nobody says when a download begins")?;
    context.connect_download_started(move |_, download| {
        let ended = Ended::default();
        give_it_a_place(download, desk.clone(), ended.clone());
        hear_its_end(download, desk.clone(), ended);
    });
    Ok(())
}

fn give_it_a_place(
    download: &Download,
    desk: DownloadDesk,
    ended: Ended,
) {
    download.connect_decide_destination(move |download, suggested| {
        let (waiting, ended, heard) = (download.clone(), ended.clone(), desk.clone());
        let suggested = SuggestedName::AsThePageGaveIt(suggested.to_owned());
        let answer = move |written| save_to(written, &waiting, &ended, &heard);
        desk.begin(address_of(download), suggested, Instant::now(), answer);
        true
    });
}

fn save_to(
    written: Option<PathBuf>,
    download: &Download,
    ended: &Ended,
    desk: &DownloadDesk,
) {
    let Some(written) = written else {
        return download.cancel();
    };
    if let Some(place) = written.to_str().filter(|_| !ended.get()) {
        return download.set_destination(place);
    }
    download.cancel();
    desk.has_ended(EndedDownload {
        from: address_of(download),
        written: Some(written),
        is_whole: false,
    });
}

fn hear_its_end(
    download: &Download,
    desk: DownloadDesk,
    ended: Ended,
) {
    let has_failed = Rc::new(Cell::new(false));
    let failing = Rc::clone(&has_failed);
    download.connect_failed(move |download, error| {
        failing.set(true);
        if !was_refused(download, error) {
            log::warn!("WebKitGTK gave up a download: {error}");
        }
    });
    download.connect_finished(move |download| {
        ended.set(true);
        let Some(written) = download.destination() else {
            return;
        };
        desk.has_ended(EndedDownload {
            from: address_of(download),
            written: Some(PathBuf::from(written.as_str())),
            is_whole: !has_failed.get(),
        });
    });
}

fn was_refused(
    download: &Download,
    error: &glib::Error,
) -> bool {
    download.destination().is_none() && error.matches(DownloadError::CancelledByUser)
}

fn address_of(download: &Download) -> String {
    let address = download.request().and_then(|request| request.uri());
    address.map(String::from).unwrap_or_default()
}
