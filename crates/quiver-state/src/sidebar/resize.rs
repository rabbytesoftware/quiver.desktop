mod key_step;
mod resize_drag;

use crate::shell::{widest_in, ShellSettings, SIDEBAR_MIN};

pub use key_step::KeyStep;
pub use resize_drag::ResizeDrag;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResizeKey {
    Left,
    Right,
    Home,
    End,
    Enter,
}

impl ResizeKey {
    pub fn read(key: &str) -> Option<Self> {
        match key {
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            "home" => Some(Self::Home),
            "end" => Some(Self::End),
            "enter" => Some(Self::Enter),
            _ => None,
        }
    }

    pub fn width_after(
        self,
        step: KeyStep,
        shell: &ShellSettings,
        window_width: f64,
    ) -> f64 {
        let current = shell.docked_width(window_width);
        let widest = widest_in(window_width);
        let moved = match self {
            Self::Home => return 0.0,
            Self::End => return widest,
            Self::Enter if current > 0.0 => return 0.0,
            Self::Enter => return shell.sidebar_width.min(widest),
            Self::Left => -step.pixels(),
            Self::Right => step.pixels(),
        };
        let target = current + moved * shell.sidebar_side.growth_sign();
        if target < 0.0 {
            return 0.0;
        }
        target.clamp(SIDEBAR_MIN, widest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::{SidebarPresence, SidebarSide};

    #[test]
    fn a_key_moves_the_edge_by_sixteen_or_with_shift_by_sixty_four() {
        for (key, step, side, expected) in [
            ("right", KeyStep::Fine, SidebarSide::Left, 316.0),
            ("left", KeyStep::Fine, SidebarSide::Left, 284.0),
            ("left", KeyStep::Fine, SidebarSide::Right, 316.0),
            ("right", KeyStep::Coarse, SidebarSide::Left, 364.0),
            ("left", KeyStep::Coarse, SidebarSide::Left, 250.0),
            ("home", KeyStep::Fine, SidebarSide::Left, 0.0),
            ("end", KeyStep::Fine, SidebarSide::Left, 640.0),
            ("enter", KeyStep::Fine, SidebarSide::Left, 0.0),
        ] {
            let shell = ShellSettings {
                sidebar_side: side,
                sidebar_width: 300.0,
                sidebar: SidebarPresence::Docked,
            };
            let read = ResizeKey::read(key).map(|key| key.width_after(step, &shell, 1200.0));
            assert_eq!(read, Some(expected), "{key}, {step:?}, {side:?}");
        }
    }

    #[test]
    fn a_hidden_sidebar_opens_with_enter_and_stays_closed_when_it_would_shrink() {
        let shell = ShellSettings {
            sidebar: SidebarPresence::Hidden,
            ..ShellSettings::default()
        };
        for (key, expected) in [(ResizeKey::Enter, 294.0), (ResizeKey::Left, 0.0)] {
            assert_eq!(
                key.width_after(KeyStep::Fine, &shell, 1200.0),
                expected,
                "{key:?}"
            );
        }
    }

    #[test]
    fn other_keys_do_nothing() {
        assert_eq!(ResizeKey::read("a"), None);
    }
}
