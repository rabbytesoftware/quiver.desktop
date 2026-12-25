use super::{Frame, SavedWindow, Screen, Size, Sizes};

const VISIBLE_FRACTION: f64 = 0.25;

#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub screen: Option<String>,
    pub frame: Frame,
    pub maximized: bool,
    pub is_where_it_was: bool,
}

impl Place {
    pub fn of(
        saved: Option<&SavedWindow>,
        screens: &[Screen],
        sizes: Sizes,
    ) -> Option<Self> {
        let first = screens.first()?;
        let Some(saved) = saved.filter(|saved| saved.frame.is_usable()) else {
            return Some(Self::centred(first, sizes.first, sizes));
        };
        let size = saved.frame.size();
        let Some(screen) = screens.iter().find(|screen| screen.name == saved.screen) else {
            return Some(Self {
                maximized: saved.maximized,
                ..Self::centred(first, size, sizes)
            });
        };
        let frame = reachable(saved.frame, screen, sizes);
        let in_sight = frame.shared_with(&screen.room()).area();
        if in_sight < frame.area() * VISIBLE_FRACTION {
            return Some(Self {
                maximized: saved.maximized,
                ..Self::centred(screen, size, sizes)
            });
        }
        Some(Self {
            screen: Some(screen.name.clone()),
            is_where_it_was: is_at(&frame, &saved.frame),
            frame,
            maximized: saved.maximized,
        })
    }

    fn centred(
        screen: &Screen,
        size: Size,
        sizes: Sizes,
    ) -> Self {
        let room = screen.room();
        Self {
            screen: Some(screen.name.clone()),
            frame: room.centred(fitting(size, &room, sizes)),
            maximized: false,
            is_where_it_was: false,
        }
    }
}

fn is_at(
    frame: &Frame,
    other: &Frame,
) -> bool {
    (frame.x, frame.y) == (other.x, other.y)
}

fn reachable(
    saved: Frame,
    screen: &Screen,
    sizes: Sizes,
) -> Frame {
    let room = screen.room();
    let frame = saved.resized(fitting(saved.size(), &room, sizes));
    let is_cut = frame.width < saved.width || frame.height < saved.height;
    if is_cut {
        return frame.moved_into(&room);
    }
    Frame {
        y: frame.y.max(room.y),
        ..frame
    }
}

fn fitting(
    size: Size,
    room: &Frame,
    sizes: Sizes,
) -> Size {
    Size {
        width: size.width.min(room.width).max(sizes.least.width),
        height: size.height.min(room.height).max(sizes.least.height),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::placement::{Edges, Space};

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

    const fn frame(
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) -> Frame {
        Frame {
            x,
            y,
            width,
            height,
        }
    }

    fn screen(
        name: &str,
        whole: Frame,
        space: Space,
    ) -> Screen {
        Screen {
            name: name.to_owned(),
            whole,
            space,
        }
    }

    fn screens() -> Vec<Screen> {
        let desk = frame(1440.0, 0.0, 1920.0, 1080.0);
        vec![
            screen("laptop", frame(0.0, 0.0, 1440.0, 900.0), Space::default()),
            screen("desk", desk, Space::default()),
        ]
    }

    fn saved(
        screen: &str,
        frame: Frame,
        maximized: bool,
    ) -> SavedWindow {
        SavedWindow {
            screen: screen.to_owned(),
            frame,
            maximized,
        }
    }

    fn placed(
        screen: &str,
        frame: Frame,
        maximized: bool,
    ) -> Place {
        Place {
            screen: Some(screen.to_owned()),
            frame,
            maximized,
            is_where_it_was: false,
        }
    }

    fn kept(
        screen: &str,
        frame: Frame,
        maximized: bool,
    ) -> Place {
        Place {
            is_where_it_was: true,
            ..placed(screen, frame, maximized)
        }
    }

    #[test]
    fn a_window_comes_back_where_it_was_unless_it_would_be_out_of_sight() {
        let cases = [
            (
                "never saved",
                None,
                placed("laptop", frame(120.0, 50.0, 1200.0, 800.0), false),
            ),
            (
                "where it was",
                Some(saved("desk", frame(1500.0, 40.0, 1000.0, 700.0), true)),
                kept("desk", frame(1500.0, 40.0, 1000.0, 700.0), true),
            ),
            (
                "a quarter in sight",
                Some(saved("laptop", frame(-750.0, 0.0, 1000.0, 700.0), false)),
                kept("laptop", frame(-750.0, 0.0, 1000.0, 700.0), false),
            ),
            (
                "less than a quarter in sight",
                Some(saved("laptop", frame(-751.0, 0.0, 1000.0, 700.0), false)),
                placed("laptop", frame(220.0, 100.0, 1000.0, 700.0), false),
            ),
            (
                "its screen is gone",
                Some(saved("projector", frame(3400.0, 0.0, 1000.0, 700.0), true)),
                placed("laptop", frame(220.0, 100.0, 1000.0, 700.0), true),
            ),
            (
                "its screen is gone and it lay where it now is centred",
                Some(saved(
                    "projector",
                    frame(220.0, 100.0, 1000.0, 700.0),
                    false,
                )),
                placed("laptop", frame(220.0, 100.0, 1000.0, 700.0), false),
            ),
            (
                "bigger than the screen",
                Some(saved("laptop", frame(0.0, 0.0, 3000.0, 2000.0), false)),
                kept("laptop", frame(0.0, 0.0, 1440.0, 900.0), false),
            ),
            (
                "smaller than the least",
                Some(saved("laptop", frame(10.0, 10.0, 20.0, 20.0), false)),
                kept("laptop", frame(10.0, 10.0, 800.0, 600.0), false),
            ),
            (
                "not a frame",
                Some(saved("laptop", frame(f64::NAN, 0.0, 900.0, 700.0), false)),
                placed("laptop", frame(120.0, 50.0, 1200.0, 800.0), false),
            ),
        ];
        for (name, saved, wanted) in cases {
            assert_eq!(
                Place::of(saved.as_ref(), &screens(), SIZES),
                Some(wanted),
                "{name}"
            );
        }
    }

    const WHOLE: Frame = frame(0.0, 0.0, 1280.0, 800.0);
    const OF_WINDOWS: Edges = Edges {
        left: 8.0,
        top: 19.0,
        right: 8.0,
        bottom: 20.0,
    };

    fn without(
        work_area: Frame,
        around: Edges,
    ) -> Space {
        Space {
            work_area: Some(work_area),
            around,
        }
    }

    #[test]
    fn the_first_window_is_centred_in_what_the_system_leaves_of_the_screen() {
        let taskbar_below = frame(0.0, 0.0, 1280.0, 752.0);
        let menu_and_dock = frame(0.0, 25.0, 1280.0, 705.0);
        let small = frame(0.0, 0.0, 640.0, 480.0);
        let far = frame(-2560.0, -200.0, 2560.0, 1440.0);
        let cases = [
            (
                "a taskbar and a title bar",
                WHOLE,
                without(taskbar_below, OF_WINDOWS),
                frame(40.0, 19.0, 1200.0, 713.0),
            ),
            (
                "a menu bar and a dock",
                WHOLE,
                without(menu_and_dock, Edges::default()),
                frame(40.0, 25.0, 1200.0, 705.0),
            ),
            (
                "a taskbar at the left of a screen further left",
                far,
                without(frame(-2460.0, -200.0, 2460.0, 1440.0), OF_WINDOWS),
                frame(-1830.0, 119.5, 1200.0, 800.0),
            ),
            (
                "nothing known of the system",
                WHOLE,
                Space::default(),
                frame(40.0, 0.0, 1200.0, 800.0),
            ),
            (
                "a work area of another screen",
                WHOLE,
                without(frame(5000.0, 0.0, 800.0, 600.0), Edges::default()),
                frame(40.0, 0.0, 1200.0, 800.0),
            ),
            (
                "a work area of all screens together",
                WHOLE,
                without(frame(0.0, 30.0, 3200.0, 1050.0), Edges::default()),
                frame(40.0, 30.0, 1200.0, 770.0),
            ),
            (
                "smaller than the least size",
                small,
                without(frame(0.0, 0.0, 640.0, 432.0), OF_WINDOWS),
                frame(8.0, 19.0, 800.0, 600.0),
            ),
        ];
        for (name, whole, space, wanted) in cases {
            assert_eq!(
                Place::of(None, &[screen("one", whole, space)], SIZES),
                Some(placed("one", wanted, false)),
                "{name}"
            );
        }
    }

    #[test]
    fn a_window_that_comes_back_can_be_reached_by_its_title_bar() {
        let taskbar_below = without(frame(0.0, 0.0, 1280.0, 752.0), OF_WINDOWS);
        let taskbar_above = without(frame(0.0, 48.0, 1280.0, 752.0), OF_WINDOWS);
        let cases = [
            (
                "it still fits",
                taskbar_below,
                frame(100.0, 60.0, 900.0, 640.0),
                kept("one", frame(100.0, 60.0, 900.0, 640.0), false),
            ),
            (
                "the taskbar is above now",
                taskbar_above,
                frame(100.0, 19.0, 900.0, 640.0),
                placed("one", frame(100.0, 67.0, 900.0, 640.0), false),
            ),
            (
                "it was above the screen",
                taskbar_below,
                frame(100.0, -30.0, 900.0, 640.0),
                placed("one", frame(100.0, 19.0, 900.0, 640.0), false),
            ),
            (
                "the screen shows less than before",
                taskbar_below,
                frame(300.0, 200.0, 1200.0, 900.0),
                placed("one", frame(72.0, 19.0, 1200.0, 713.0), false),
            ),
            (
                "only its title bar is above the taskbar",
                taskbar_below,
                frame(100.0, 700.0, 900.0, 640.0),
                placed("one", frame(190.0, 55.5, 900.0, 640.0), false),
            ),
        ];
        for (name, space, lay, wanted) in cases {
            assert_eq!(
                Place::of(
                    Some(&saved("one", lay, false)),
                    &[screen("one", WHOLE, space)],
                    SIZES
                ),
                Some(wanted),
                "{name}"
            );
        }
    }

    #[test]
    fn no_screen_gives_no_place() {
        assert_eq!(Place::of(None, &[], SIZES), None);
    }
}
