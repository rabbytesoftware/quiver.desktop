use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;
use std::time::Instant;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2DownloadOperation, ICoreWebView2DownloadStartingEventArgs, ICoreWebView2_4,
    COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON, COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED,
    COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED, COREWEBVIEW2_DOWNLOAD_STATE,
    COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED, COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS,
};
use webview2_com::{take_pwstr, DownloadStartingEventHandler, StateChangedEventHandler};
use windows::core::{Interface as _, Result, HSTRING, PWSTR};
use wry::{WebView, WebViewExtWindows as _};

use crate::services::arrow_windows::embedded::page::{EndedDownload, PageDownloads};

pub(super) fn hear_downloads(
    view: &WebView,
    downloads: PageDownloads,
) -> Result<()> {
    let handler = DownloadStartingEventHandler::create(Box::new(move |_, args| {
        args.map_or(Ok(()), |args| begin_or_cancel(&args, &downloads))
    }));
    let mut token = 0;
    unsafe {
        view.webview()
            .cast::<ICoreWebView2_4>()?
            .add_DownloadStarting(&handler, &mut token)
    }
}

fn begin_or_cancel(
    args: &ICoreWebView2DownloadStartingEventArgs,
    downloads: &PageDownloads,
) -> Result<()> {
    begin(args, downloads).or_else(|error| {
        log::warn!("a download of an arrow's page could not begin: {error}");
        unsafe { args.SetCancel(true) }
    })
}

fn begin(
    args: &ICoreWebView2DownloadStartingEventArgs,
    downloads: &PageDownloads,
) -> Result<()> {
    let download = unsafe { args.DownloadOperation() }?;
    let suggested = text(|place| unsafe { args.ResultFilePath(place) })?;
    let address = address_of(&download)?;
    let begun = downloads.begin(address.clone(), Path::new(&suggested), Instant::now());
    let Some(written) = begun else {
        return unsafe { args.SetCancel(true) };
    };
    follow(args, &download, &written, downloads).inspect_err(|_| {
        downloads.has_ended(&EndedDownload {
            from: address,
            written: Some(written),
            is_whole: false,
        });
    })
}

fn follow(
    args: &ICoreWebView2DownloadStartingEventArgs,
    download: &ICoreWebView2DownloadOperation,
    written: &Path,
    downloads: &PageDownloads,
) -> Result<()> {
    unsafe { args.SetResultFilePath(&HSTRING::from(written)) }?;
    let (written, downloads) = (written.to_owned(), downloads.clone());
    let listener = Rc::new(Cell::new(0));
    let own = Rc::clone(&listener);
    let handler = StateChangedEventHandler::create(Box::new(move |download, _| {
        download.map_or(Ok(()), |download| {
            hear_a_change(&download, &written, &downloads, own.get())
        })
    }));
    let mut token = 0;
    unsafe { download.add_StateChanged(&handler, &mut token) }?;
    listener.set(token);
    Ok(())
}

fn hear_a_change(
    download: &ICoreWebView2DownloadOperation,
    written: &Path,
    downloads: &PageDownloads,
    listener: i64,
) -> Result<()> {
    let mut state = COREWEBVIEW2_DOWNLOAD_STATE::default();
    let mut reason = COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON::default();
    unsafe {
        download.State(&mut state)?;
        download.InterruptReason(&mut reason)?;
    }
    let goes_on = state == COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS
        || reason == COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED;
    if goes_on {
        return Ok(());
    }
    if reason == COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED {
        downloads.was_given_up(written);
        return Ok(());
    }
    let is_whole = state == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED;
    downloads.has_ended(&EndedDownload {
        from: address_of(download)?,
        written: Some(written.to_owned()),
        is_whole,
    });
    if !is_whole {
        log::warn!("WebView2 gave up a download: {reason:?}");
        cancel_for_good(download, listener);
    }
    Ok(())
}

fn cancel_for_good(
    download: &ICoreWebView2DownloadOperation,
    listener: i64,
) {
    let unheard = unsafe { download.remove_StateChanged(listener) };
    let cancelled = unheard.and_then(|()| unsafe { download.Cancel() });
    if let Err(error) = cancelled {
        log::warn!("a download that failed can still be resumed: {error}");
    }
}

fn address_of(download: &ICoreWebView2DownloadOperation) -> Result<String> {
    text(|place| unsafe { download.Uri(place) })
}

fn text(read: impl FnOnce(*mut PWSTR) -> Result<()>) -> Result<String> {
    let mut place = PWSTR::null();
    read(&mut place)?;
    Ok(take_pwstr(place))
}
