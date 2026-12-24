use gpui::WindowBackgroundAppearance;
use quiver_theme::gradient::Backing;
use quiver_theme::system_backing;

use super::presenting::{presenting, Presenting};

pub fn backing() -> Backing {
    backing_under(presenting(), system_backing())
}

fn backing_under(
    presenting: Presenting,
    system: Backing,
) -> Backing {
    match presenting {
        Presenting::Composed => system,
        Presenting::Plain => Backing::Opaque,
    }
}

pub(super) fn background_of(backing: Backing) -> WindowBackgroundAppearance {
    match backing {
        Backing::Translucent => WindowBackgroundAppearance::Transparent,
        Backing::Untinted => WindowBackgroundAppearance::Blurred,
        Backing::Opaque => WindowBackgroundAppearance::Opaque,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_system_gets_the_window_background_crowbar_gives_it() {
        let wanted = match std::env::consts::OS {
            "macos" => WindowBackgroundAppearance::Transparent,
            "windows" => WindowBackgroundAppearance::Blurred,
            _ => WindowBackgroundAppearance::Opaque,
        };
        assert_eq!(background_of(system_backing()), wanted);
    }

    #[test]
    fn nothing_is_see_through_without_composition() {
        for system in [Backing::Translucent, Backing::Untinted, Backing::Opaque] {
            assert_eq!(backing_under(Presenting::Composed, system), system);
            assert_eq!(backing_under(Presenting::Plain, system), Backing::Opaque);
        }
    }
}
