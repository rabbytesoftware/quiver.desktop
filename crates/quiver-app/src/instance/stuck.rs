use quiver_state::i18n::en::app;
use quiver_state::i18n::{Locale, Translator};

pub fn say_stuck() {
    let text = Translator::new(Locale::En).t(app::ALREADY_RUNNING);
    eprintln!("{text}");
    #[cfg(windows)]
    quiver_platform::windows::show_error(quiver_platform::window::MAIN_WINDOW.title, &text);
}
