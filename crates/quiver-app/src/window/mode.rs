use gpui::{App, Window, WindowAppearance};
use quiver_platform::Tone;
use quiver_state::shell::ThemePreference;
use quiver_theme::Mode;
use quiver_ui::{install, ActiveQuiver as _};

pub(super) fn mode_of(
    preference: ThemePreference,
    system: WindowAppearance,
) -> Mode {
    let system_is_dark = matches!(
        system,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    );
    match preference.is_dark(system_is_dark) {
        true => Mode::Dark,
        false => Mode::Light,
    }
}

pub fn tone_of(mode: Mode) -> Tone {
    match mode {
        Mode::Light => Tone::Light,
        Mode::Dark => Tone::Dark,
    }
}

pub fn tone(cx: &App) -> Tone {
    tone_of(cx.quiver().mode)
}

pub(super) fn follow_system(
    window: &Window,
    cx: &mut App,
) {
    let preference = crate::model::app_model(cx).read(cx).theme;
    let mode = mode_of(preference, window.appearance());
    if cx.quiver().mode == mode {
        return;
    }
    install(cx, mode);
    cx.refresh_windows();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_wins_over_the_system_and_no_choice_follows_it() {
        use ThemePreference::{Dark, Light, System};
        const LIGHT: [WindowAppearance; 2] =
            [WindowAppearance::Light, WindowAppearance::VibrantLight];
        const DARK: [WindowAppearance; 2] = [WindowAppearance::Dark, WindowAppearance::VibrantDark];
        for (preference, on_light, on_dark) in [
            (System, Mode::Light, Mode::Dark),
            (Light, Mode::Light, Mode::Light),
            (Dark, Mode::Dark, Mode::Dark),
        ] {
            for appearance in LIGHT {
                assert_eq!(mode_of(preference, appearance), on_light, "{preference:?}");
            }
            for appearance in DARK {
                assert_eq!(mode_of(preference, appearance), on_dark, "{preference:?}");
            }
        }
    }
}
