use super::geometry::SidebarSide;
use super::sidebar_presence::SidebarPresence;

pub const SIDEBAR_MIN: f64 = 250.0;
pub const SIDEBAR_MAX: f64 = 640.0;
pub const SIDEBAR_DEFAULT: f64 = 294.0;
pub const SHELL_STORAGE_KEY: &str = "quiver.shell";

const CLOSES_BELOW: f64 = SIDEBAR_MIN / 2.0;
const WINDOW_SHARE: f64 = 0.8;

pub fn normalise_side(value: Option<&str>) -> SidebarSide {
    match value {
        Some("right") => SidebarSide::Right,
        _ => SidebarSide::Left,
    }
}

pub fn normalise_width(value: Option<f64>) -> f64 {
    match value {
        Some(width) if width.is_finite() => width.clamp(SIDEBAR_MIN, SIDEBAR_MAX),
        _ => SIDEBAR_DEFAULT,
    }
}

pub fn widest_in(window_width: f64) -> f64 {
    (window_width * WINDOW_SHARE).clamp(SIDEBAR_MIN, SIDEBAR_MAX)
}

pub fn settled_width(
    width: f64,
    window_width: f64,
) -> f64 {
    if width < CLOSES_BELOW {
        return 0.0;
    }
    width.clamp(SIDEBAR_MIN, widest_in(window_width))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ShellSettings {
    pub sidebar_side: SidebarSide,
    pub sidebar_width: f64,
    pub sidebar: SidebarPresence,
}

impl Default for ShellSettings {
    fn default() -> Self {
        Self {
            sidebar_side: SidebarSide::Left,
            sidebar_width: SIDEBAR_DEFAULT,
            sidebar: SidebarPresence::Docked,
        }
    }
}

impl ShellSettings {
    pub fn from_stored(
        side: Option<&str>,
        width: Option<f64>,
        hidden: Option<bool>,
    ) -> Self {
        let sidebar = match hidden {
            Some(true) => SidebarPresence::Hidden,
            _ => SidebarPresence::Docked,
        };
        Self {
            sidebar_side: normalise_side(side),
            sidebar_width: normalise_width(width),
            sidebar,
        }
    }

    pub fn set_side(
        &mut self,
        side: SidebarSide,
    ) {
        self.sidebar_side = side;
    }

    pub fn commit_width(
        &mut self,
        width: f64,
    ) {
        if width <= 0.0 {
            self.sidebar = SidebarPresence::Hidden;
            return;
        }
        self.sidebar = SidebarPresence::Docked;
        self.sidebar_width = normalise_width(Some(width.round()));
    }

    pub fn shown_width(
        &self,
        window_width: f64,
    ) -> f64 {
        self.sidebar_width.min(widest_in(window_width))
    }

    pub fn docked_width(
        &self,
        window_width: f64,
    ) -> f64 {
        if !self.sidebar.is_docked() {
            return 0.0;
        }
        self.shown_width(window_width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_starts_docked_on_the_left_at_the_width_of_the_board() {
        assert_eq!(
            ShellSettings::default(),
            ShellSettings {
                sidebar_side: SidebarSide::Left,
                sidebar_width: 294.0,
                sidebar: SidebarPresence::Docked,
            }
        );
    }

    #[test]
    fn a_width_settles_in_the_bounds_or_closes() {
        for (width, window, expected) in [
            (124.0, 1200.0, 0.0),
            (125.0, 1200.0, 250.0),
            (400.0, 1200.0, 400.0),
            (900.0, 1200.0, 640.0),
            (900.0, 700.0, 560.0),
        ] {
            assert_eq!(
                settled_width(width, window),
                expected,
                "{width} in {window}"
            );
        }
    }

    #[test]
    fn closing_keeps_the_width_for_the_next_time() {
        let mut shell = ShellSettings::default();
        shell.commit_width(420.4);
        shell.commit_width(0.0);
        assert_eq!(
            shell,
            ShellSettings {
                sidebar_width: 420.0,
                sidebar: SidebarPresence::Hidden,
                ..ShellSettings::default()
            }
        );
        shell.commit_width(300.0);
        assert_eq!(
            shell,
            ShellSettings {
                sidebar_width: 300.0,
                ..ShellSettings::default()
            }
        );
    }

    #[test]
    fn only_a_docked_sidebar_takes_room_and_a_small_window_squeezes_it() {
        for (sidebar, window, expected) in [
            (SidebarPresence::Docked, 1200.0, 294.0),
            (SidebarPresence::Docked, 350.0, 280.0),
            (SidebarPresence::Hidden, 1200.0, 0.0),
            (SidebarPresence::Peeking, 1200.0, 0.0),
        ] {
            let shell = ShellSettings {
                sidebar,
                ..ShellSettings::default()
            };
            assert_eq!(
                shell.docked_width(window),
                expected,
                "{sidebar:?} in {window}"
            );
        }
    }

    #[test]
    fn a_hidden_sidebar_keeps_the_width_it_is_shown_with() {
        let shell = ShellSettings {
            sidebar: SidebarPresence::Peeking,
            ..ShellSettings::default()
        };
        assert_eq!(
            (shell.shown_width(1200.0), shell.shown_width(350.0)),
            (294.0, 280.0)
        );
    }

    #[test]
    fn what_was_stored_reads_back_and_bad_values_are_repaired() {
        let right = ShellSettings {
            sidebar_side: SidebarSide::Right,
            sidebar_width: 300.0,
            sidebar: SidebarPresence::Hidden,
        };
        let wide = |sidebar_width| ShellSettings {
            sidebar_width,
            ..ShellSettings::default()
        };
        for (side, width, hidden, expected) in [
            (Some("right"), Some(300.0), Some(true), right),
            (Some("up"), None, None, ShellSettings::default()),
            (None, Some(f64::NAN), Some(false), ShellSettings::default()),
            (None, Some(50.0), None, wide(SIDEBAR_MIN)),
            (None, Some(900.0), None, wide(SIDEBAR_MAX)),
        ] {
            assert_eq!(ShellSettings::from_stored(side, width, hidden), expected);
        }
    }

    #[test]
    fn the_sidebar_moves_to_the_other_side() {
        let mut shell = ShellSettings::default();
        shell.set_side(SidebarSide::Right);
        assert_eq!(
            shell,
            ShellSettings {
                sidebar_side: SidebarSide::Right,
                ..ShellSettings::default()
            }
        );
    }
}
