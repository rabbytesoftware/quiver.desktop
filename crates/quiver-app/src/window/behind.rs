use gpui::{App, Global, Window};
use quiver_platform::behind_windows::Glass;
use quiver_theme::gradient::Backing;
use quiver_theme::system_backing;
use quiver_ui::ActiveQuiver as _;

use super::painter::Painter;
use super::presenting::{presenting, Presenting};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Behind {
    presenting: Presenting,
    glass: Glass,
    painter: Painter,
}

impl Global for Behind {}

impl Behind {
    pub fn install(cx: &mut App) -> Backing {
        let behind = Self {
            presenting: presenting(),
            glass: Glass::now(),
            painter: Painter::Adapter,
        };
        cx.set_global(behind);
        behind.backing()
    }

    pub fn wanted(cx: &App) -> Backing {
        let behind = cx.try_global::<Self>();
        behind.map_or(cx.quiver().backing, |behind| behind.backing())
    }

    pub fn hear(
        glass: Glass,
        cx: &mut App,
    ) {
        Self::change(|behind| Self { glass, ..behind }, cx);
    }

    pub(super) fn look_at(
        window: &Window,
        cx: &mut App,
    ) {
        let painter = Painter::of(window.gpu_specs().as_ref());
        Self::change(|behind| Self { painter, ..behind }, cx);
    }

    fn change(
        change: impl FnOnce(Self) -> Self,
        cx: &mut App,
    ) {
        let Some(before) = cx.try_global::<Self>().copied() else {
            return;
        };
        let after = change(before);
        if after != before {
            cx.set_global(after);
        }
    }

    fn backing(self) -> Backing {
        self.over(system_backing())
    }

    fn over(
        self,
        system: Backing,
    ) -> Backing {
        match (self.presenting, self.glass, self.painter) {
            (Presenting::Composed, Glass::Drawn, Painter::Adapter) => system,
            _ => Backing::Opaque,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLEAR: Behind = Behind {
        presenting: Presenting::Composed,
        glass: Glass::Drawn,
        painter: Painter::Adapter,
    };

    #[test]
    fn nothing_is_see_through_where_the_system_draws_nothing_behind_the_window() {
        for system in [Backing::Translucent, Backing::Untinted, Backing::Opaque] {
            assert_eq!(CLEAR.over(system), system);
            for behind in [
                Behind {
                    presenting: Presenting::Plain,
                    ..CLEAR
                },
                Behind {
                    glass: Glass::Missing,
                    ..CLEAR
                },
                Behind {
                    painter: Painter::Software,
                    ..CLEAR
                },
            ] {
                assert_eq!(behind.over(system), Backing::Opaque, "{behind:?}");
            }
        }
    }
}
