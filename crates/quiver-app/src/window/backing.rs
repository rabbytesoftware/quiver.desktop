use gpui::WindowBackgroundAppearance;
use quiver_theme::gradient::Backing;

pub(super) fn background_of(backing: Backing) -> WindowBackgroundAppearance {
    match backing {
        Backing::Translucent => WindowBackgroundAppearance::Transparent,
        Backing::Untinted => WindowBackgroundAppearance::Blurred,
        Backing::Opaque => WindowBackgroundAppearance::Opaque,
    }
}

#[cfg(test)]
mod tests {
    use quiver_theme::system_backing;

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
}
