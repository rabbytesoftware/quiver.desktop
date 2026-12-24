use std::sync::{Mutex, OnceLock};

use gtk::glib;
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
            #[allow(deprecated)]
            let (tx, rx) = glib::MainContext::channel::<GtkJob>(glib::Priority::DEFAULT);
            rx.attach(None, move |job| {
                job();
                glib::ControlFlow::Continue
            });
            let _ = ready_tx.send(Ok(tx));
            gtk::main();
        })
        .map_err(|e| e.to_string())?;
    let jobs = ready_rx.recv().map_err(|e| e.to_string())??;
    Ok(Mutex::new(jobs))
}
