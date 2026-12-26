use std::cell::Cell;
use std::sync::OnceLock;

use gtk::glib;
use gtk::glib::prelude::Cast as _;
use gtk::prelude::GtkSettingsExt as _;
use quiver_platform::Tone;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;

pub type GtkJob = Box<dyn FnOnce() + Send>;

static THREAD: OnceLock<Result<UnboundedSender<GtkJob>, String>> = OnceLock::new();

pub fn ensure() -> Result<(), String> {
    THREAD
        .get_or_init(start)
        .as_ref()
        .map(drop)
        .map_err(Clone::clone)
}

pub fn post(job: GtkJob) -> Result<(), String> {
    let jobs = THREAD.get_or_init(start).as_ref().map_err(Clone::clone)?;
    jobs.send(job).map_err(|e| e.to_string())
}

pub fn after_what_was_queued(then: impl FnOnce() + 'static) {
    on_the_next_turn(move || {
        hear_the_x_server();
        then();
    });
}

fn on_the_next_turn(work: impl FnOnce() + 'static) {
    let work = Cell::new(Some(work));
    glib::idle_add_local_full(glib::Priority::DEFAULT, move || {
        if let Some(work) = work.take() {
            work();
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

async fn work_on(mut jobs: UnboundedReceiver<GtkJob>) {
    while let Some(job) = jobs.recv().await {
        outside_of_this_future(job).await;
    }
}

async fn outside_of_this_future(job: GtkJob) {
    let (finished, is_finished) = oneshot::channel();
    on_the_next_turn(move || {
        job();
        hear_the_x_server();
        finished.send(()).ok();
    });
    is_finished.await.ok();
}

fn start() -> Result<UnboundedSender<GtkJob>, String> {
    let (ready_tx, ready_rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("quiver-gtk".into())
        .spawn(move || {
            if let Err(e) = gtk::init() {
                let _ = ready_tx.send(Err(format!("GTK did not start: {e}")));
                return;
            }
            survive_x_errors();
            let (tx, rx) = unbounded_channel();
            glib::MainContext::default().spawn_local(work_on(rx));
            let _ = ready_tx.send(Ok(tx));
            gtk::main();
        })
        .map_err(|e| e.to_string())?;
    ready_rx.recv().map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_job_may_turn_the_loop_itself_and_no_other_job_starts_meanwhile() {
        let (said, mut heard) = unbounded_channel();
        let next = said.clone();
        post(Box::new(move || {
            post(Box::new(move || next.send("next job").unwrap())).unwrap();
            let context = glib::MainContext::default();
            let in_a_future = said.clone();
            context.spawn_local(async move { in_a_future.send("future").unwrap() });
            while context.iteration(false) {}
            said.send("job").unwrap();
        }))
        .unwrap();
        for wanted in ["future", "job", "next job"] {
            assert_eq!(heard.recv().await, Some(wanted));
        }
    }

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
