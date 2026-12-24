use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use webkit2gtk::{
    Download, DownloadExt as _, URIRequestExt as _, WebContextExt as _, WebViewExt as _,
};
use wry::{WebView, WebViewExtUnix as _};

use crate::services::arrow_windows::embedded::page::{EndedDownload, PageDownloads};

pub(super) fn hear_downloads(
    view: &WebView,
    downloads: PageDownloads,
) -> Result<(), String> {
    let context = view
        .webview()
        .context()
        .ok_or("nobody says how a download ends")?;
    context.connect_download_started(move |_, download| hear_its_end(download, downloads.clone()));
    Ok(())
}

fn hear_its_end(
    download: &Download,
    downloads: PageDownloads,
) {
    let has_failed = Rc::new(Cell::new(false));
    let failing = Rc::clone(&has_failed);
    download.connect_failed(move |_, error| {
        log::warn!("WebKitGTK gave up a download: {error}");
        failing.set(true);
    });
    download.connect_finished(move |download| {
        let Some(written) = download.destination() else {
            log::warn!("a download of an arrow's page ended before it had a place");
            return;
        };
        downloads.has_ended(&EndedDownload {
            from: address_of(download),
            written: Some(PathBuf::from(written.as_str())),
            is_whole: !has_failed.get(),
        });
    });
}

fn address_of(download: &Download) -> String {
    let address = download.request().and_then(|request| request.uri());
    address.map(String::from).unwrap_or_default()
}
