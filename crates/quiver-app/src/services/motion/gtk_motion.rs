use std::thread;

use gtk::glib::prelude::ObjectExt as _;
use gtk::prelude::GtkSettingsExt as _;
use quiver_platform::motion::MotionPreference;

use crate::services::gtk_thread;

const ANIMATIONS: &str = "gtk-enable-animations";

pub(super) struct GtkMotion;

impl GtkMotion {
    pub fn told_to(tell: impl Fn(MotionPreference) + Send + 'static) -> Result<Self, String> {
        thread::Builder::new()
            .name("quiver-motion".into())
            .spawn(move || {
                if let Err(error) = follow_once_gtk_runs(tell) {
                    log::warn!("how much motion is wanted is not known: {error}");
                }
            })
            .map_err(|error| error.to_string())?;
        Ok(Self)
    }
}

fn follow_once_gtk_runs(tell: impl Fn(MotionPreference) + Send + 'static) -> Result<(), String> {
    gtk_thread::post(Box::new(move || match gtk::Settings::default() {
        Some(settings) => follow(&settings, tell),
        None => log::warn!("GTK does not say how much motion is wanted"),
    }))
}

fn follow(
    settings: &gtk::Settings,
    tell: impl Fn(MotionPreference) + 'static,
) {
    tell(wanted_by(settings));
    settings.connect_notify_local(Some(ANIMATIONS), move |settings, _| {
        tell(wanted_by(settings));
    });
}

fn wanted_by(settings: &gtk::Settings) -> MotionPreference {
    MotionPreference::animated(settings.is_gtk_enable_animations())
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use super::*;

    fn turn_animations(is_on: bool) {
        gtk_thread::post(Box::new(move || {
            let settings = gtk::Settings::default().unwrap();
            settings.set_gtk_enable_animations(is_on);
        }))
        .unwrap();
    }

    #[test]
    fn the_setting_is_told_at_once_and_at_each_change() {
        let (told, tells) = channel();
        GtkMotion::told_to(move |preference| told.send(preference).unwrap()).unwrap();
        let is_on = tells.recv().unwrap() == MotionPreference::Full;
        for is_on in [!is_on, is_on] {
            turn_animations(is_on);
            assert_eq!(tells.recv(), Ok(MotionPreference::animated(is_on)));
        }
    }
}
