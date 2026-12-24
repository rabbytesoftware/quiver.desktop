use std::cell::Cell;
use std::sync::{Mutex, OnceLock};

use gtk::glib;
use gtk::glib::prelude::Cast as _;
use gtk::prelude::GtkSettingsExt as _;
use quiver_platform::Tone;

pub type GtkJob = Box<dyn FnOnce() + Send>;

static THREAD: OnceLock<Result<Mutex<glib::Sender<GtkJob>>, String>> = OnceLock::new();

pub fn ensure() -> Result<(), String> {
    THREAD
        .get_or_init(start)
        .as_ref()
        .map(drop)
        .map_err(Clone::clone)
}

pub fn post(job: GtkJob) -> Result<(), String> {
    let jobs = THREAD.get_or_init(start).as_ref().map_err(Clone::clone)?;
    jobs.lock()
        .map_err(|e| e.to_string())?
        .send(job)
        .map_err(|e| e.to_string())
}

pub fn when_at_rest(then: impl FnOnce() + 'static) {
    let then = Cell::new(Some(then));
    glib::idle_add_local_full(glib::Priority::DEFAULT, move || {
        hear_the_x_server();
        if let Some(then) = then.take() {
            then();
        }
        glib::ControlFlow::Break
    });
}

fn hear_the_x_server() {
    let Some(display) = x11_display() else {
        return;
    };
    let refused = display.error_trap_pop();
    display.error_trap_push();
    if refused != 0 {
        log::warn!("the X server refused something of GTK's: error {refused}");
    }
}

fn survive_x_errors() {
    if let Some(display) = x11_display() {
        display.error_trap_push();
    }
}

fn x11_display() -> Option<gdkx11::X11Display> {
    gtk::gdk::Display::default()?.downcast().ok()
}

pub fn wear(tone: Tone) {
    if let Some(settings) = gtk::Settings::default() {
        settings.set_gtk_application_prefer_dark_theme(tone == Tone::Dark);
    }
}

fn start() -> Result<Mutex<glib::Sender<GtkJob>>, String> {
    let (ready_tx, ready_rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("quiver-gtk".into())
        .spawn(move || {
            if let Err(e) = gtk::init() {
                let _ = ready_tx.send(Err(format!("GTK did not start: {e}")));
                return;
            }
            survive_x_errors();
            #[allow(deprecated)]
            let (tx, rx) = glib::MainContext::channel::<GtkJob>(glib::Priority::DEFAULT);
            rx.attach(None, move |job| {
                job();
                hear_the_x_server();
                glib::ControlFlow::Continue
            });
            let _ = ready_tx.send(Ok(tx));
            gtk::main();
        })
        .map_err(|e| e.to_string())?;
    let jobs = ready_rx.recv().map_err(|e| e.to_string())??;
    Ok(Mutex::new(jobs))
}

#[cfg(test)]
mod tests {
    use tokio::sync::mpsc::unbounded_channel;

    use super::*;

    #[tokio::test]
    async fn rest_comes_only_after_what_still_waits_on_the_thread() {
        let (said, mut heard) = unbounded_channel();
        post(Box::new(move || {
            let (first, last) = (said.clone(), said);
            glib::idle_add_local_full(glib::Priority::DEFAULT, move || {
                first.send("closed").unwrap();
                glib::ControlFlow::Break
            });
            when_at_rest(move || last.send("at rest").unwrap());
        }))
        .unwrap();
        assert_eq!(heard.recv().await, Some("closed"));
        assert_eq!(heard.recv().await, Some("at rest"));
        assert_eq!(heard.recv().await, None);
    }
}
