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

pub fn after_what_was_queued(then: impl FnOnce() + 'static) {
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
    async fn what_was_queued_comes_first_and_work_of_a_lower_priority_is_not_waited_for() {
        let (said, mut heard) = unbounded_channel();
        post(Box::new(move || {
            for (priority, what) in [
                (glib::Priority::LOW, "lower"),
                (glib::Priority::DEFAULT, "queued"),
            ] {
                let said = said.clone();
                glib::idle_add_local_full(priority, move || {
                    said.send(what).unwrap();
                    glib::ControlFlow::Break
                });
            }
            after_what_was_queued(move || said.send("after").unwrap());
        }))
        .unwrap();
        for wanted in [Some("queued"), Some("after"), Some("lower"), None] {
            assert_eq!(heard.recv().await, wanted);
        }
    }
}
