use gpui::{point, px, size, App, Bounds, DisplayId, Pixels, Point, WindowBounds};
use quiver_platform::placement::{Place, SavedWindow, Screen, Sizes};

use super::super::closing::is_leaving;
use super::screens::{bounds_of, displays, name_of, screen_of};

const STEP: Pixels = px(24.0);

pub(in super::super) struct Opening {
    pub bounds: WindowBounds,
    pub display: Option<DisplayId>,
    pub returns_to: Option<Point<Pixels>>,
}

impl Opening {
    pub fn of(
        saved: Option<&SavedWindow>,
        sizes: Sizes,
        cx: &mut App,
    ) -> Self {
        let taken = corners(cx);
        let displays = displays(cx);
        let screens: Vec<Screen> = displays
            .iter()
            .map(|display| screen_of(display, cx))
            .collect();
        let Some(place) = Place::of(saved, &screens, sizes) else {
            let first = size(px(sizes.first.width as f32), px(sizes.first.height as f32));
            return Self {
                bounds: WindowBounds::Windowed(Bounds::centered(None, first, cx)),
                display: None,
                returns_to: None,
            };
        };
        let bounds = beside(bounds_of(place.frame), &taken);
        let returns_to = (place.is_where_it_was && !place.maximized).then_some(bounds.origin);
        Self {
            bounds: match place.maximized {
                true => WindowBounds::Maximized(bounds),
                false => WindowBounds::Windowed(bounds),
            },
            display: displays
                .iter()
                .find(|display| Some(name_of(display)) == place.screen)
                .map(|display| display.id()),
            returns_to,
        }
    }
}

fn corners(cx: &mut App) -> Vec<Point<Pixels>> {
    let open = cx.windows().into_iter();
    let staying: Vec<_> = open
        .filter(|window| !is_leaving(window.window_id(), cx))
        .collect();
    staying
        .into_iter()
        .filter_map(|open| open.update(cx, |_, window, _| window.bounds().origin).ok())
        .collect()
}

fn beside(
    bounds: Bounds<Pixels>,
    taken: &[Point<Pixels>],
) -> Bounds<Pixels> {
    let mut origin = bounds.origin;
    while taken.contains(&origin) {
        origin += point(STEP, STEP);
    }
    Bounds { origin, ..bounds }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_platform::placement::{Edges, Frame, Size, Space};

    use super::super::ScreenSpaces;
    use super::*;

    const SIZES: Sizes = Sizes {
        first: Size {
            width: 1200.0,
            height: 800.0,
        },
        least: Size {
            width: 800.0,
            height: 600.0,
        },
    };

    fn saved_at(
        x: f64,
        y: f64,
        screen: &str,
    ) -> SavedWindow {
        SavedWindow {
            screen: screen.to_owned(),
            frame: Frame {
                x,
                y,
                width: 1010.0,
                height: 640.0,
            },
            maximized: false,
        }
    }

    fn bounds_of_the_first(cx: &App) -> Bounds<Pixels> {
        displays(cx)[0].bounds()
    }

    fn at(
        x: f32,
        y: f32,
    ) -> Bounds<Pixels> {
        Bounds {
            origin: point(px(x), px(y)),
            size: size(px(900.0), px(580.0)),
        }
    }

    #[test]
    fn a_window_never_opens_exactly_on_another() {
        let taken = [at(100.0, 80.0).origin, at(124.0, 104.0).origin];
        assert_eq!(beside(at(100.0, 80.0), &taken), at(148.0, 128.0));
        assert_eq!(beside(at(101.0, 80.0), &taken), at(101.0, 80.0));
    }

    #[gpui::test]
    fn a_window_opens_in_what_the_system_leaves_of_its_screen(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let whole = bounds_of_the_first(cx);
            ScreenSpaces::install(cx, |_, whole| {
                let work_area = Frame {
                    y: whole.y + 40.0,
                    height: 700.0,
                    ..whole
                };
                Ok(Space {
                    work_area: Some(work_area),
                    around: Edges {
                        top: 30.0,
                        ..Edges::default()
                    },
                })
            });
            let opened = Opening::of(None, SIZES, cx).bounds.get_bounds();
            assert_eq!(opened.top(), whole.top() + px(70.0));
            assert_eq!(opened.size, size(px(1200.0), px(670.0)));
        });
    }

    #[gpui::test]
    fn only_a_window_that_was_kept_returns_to_its_place(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let here = name_of(&displays(cx)[0]);
            let kept = Opening::of(Some(&saved_at(140.0, 90.0, &here)), SIZES, cx);
            assert_eq!(kept.returns_to, Some(point(px(140.0), px(90.0))));

            let centred = Opening::of(None, SIZES, cx).bounds.get_bounds().origin;
            let (x, y) = (f64::from(centred.x), f64::from(centred.y));
            let moved = Opening::of(Some(&saved_at(x, y, "a screen that is gone")), SIZES, cx);
            assert_eq!(moved.returns_to, None);

            let maximized = SavedWindow {
                maximized: true,
                ..saved_at(140.0, 90.0, &here)
            };
            assert_eq!(Opening::of(Some(&maximized), SIZES, cx).returns_to, None);
        });
    }
}
