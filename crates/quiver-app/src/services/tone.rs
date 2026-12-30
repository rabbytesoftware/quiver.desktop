use quiver_platform::Tone;
use quiver_theme::Mode;

pub fn tone_of(mode: Mode) -> Tone {
    match mode {
        Mode::Light => Tone::Light,
        Mode::Dark => Tone::Dark,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_system_draws_is_as_light_or_dark_as_quiver() {
        assert_eq!(tone_of(Mode::Light), Tone::Light);
        assert_eq!(tone_of(Mode::Dark), Tone::Dark);
    }
}
