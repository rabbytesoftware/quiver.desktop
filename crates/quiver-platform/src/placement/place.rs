use super::{Frame, SavedWindow, Screen};

const VISIBLE_FRACTION: f64 = 0.25;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sizes {
    pub first: (f64, f64),
    pub least: (f64, f64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub screen: Option<String>,
    pub frame: Frame,
    pub maximized: bool,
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
        let size = (saved.frame.width, saved.frame.height);
        let Some(screen) = screens.iter().find(|screen| screen.name == saved.screen) else {
            return Some(Self {
                maximized: saved.maximized,
                ..Self::centred(first, size, sizes)
            });
        };
        let frame = saved.frame.resized(fitting(size, screen, sizes));
        if frame.shared_area(&screen.frame) < frame.area() * VISIBLE_FRACTION {
            return Some(Self {
                maximized: saved.maximized,
                ..Self::centred(screen, size, sizes)
            });
        }
        Some(Self {
            screen: Some(screen.name.clone()),
            frame,
            maximized: saved.maximized,
        })
    }

    fn centred(
        screen: &Screen,
        size: (f64, f64),
        sizes: Sizes,
    ) -> Self {
        Self {
            screen: Some(screen.name.clone()),
            frame: screen.frame.centred(fitting(size, screen, sizes)),
            maximized: false,
        }
    }
}

fn fitting(
    (width, height): (f64, f64),
    screen: &Screen,
    sizes: Sizes,
) -> (f64, f64) {
    (
        width.max(sizes.least.0).min(screen.frame.width),
        height.max(sizes.least.1).min(screen.frame.height),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: Sizes = Sizes {
        first: (1200.0, 800.0),
        least: (800.0, 600.0),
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

    fn screens() -> Vec<Screen> {
        vec![
            Screen {
                name: "laptop".to_owned(),
                frame: frame(0.0, 0.0, 1440.0, 900.0),
            },
            Screen {
                name: "desk".to_owned(),
                frame: frame(1440.0, 0.0, 1920.0, 1080.0),
            },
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
                placed("desk", frame(1500.0, 40.0, 1000.0, 700.0), true),
            ),
            (
                "a quarter in sight",
                Some(saved("laptop", frame(-750.0, 0.0, 1000.0, 700.0), false)),
                placed("laptop", frame(-750.0, 0.0, 1000.0, 700.0), false),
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
                "bigger than the screen",
                Some(saved("laptop", frame(0.0, 0.0, 3000.0, 2000.0), false)),
                placed("laptop", frame(0.0, 0.0, 1440.0, 900.0), false),
            ),
            (
                "smaller than the least",
                Some(saved("laptop", frame(10.0, 10.0, 20.0, 20.0), false)),
                placed("laptop", frame(10.0, 10.0, 800.0, 600.0), false),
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

    #[test]
    fn a_screen_smaller_than_the_least_size_still_holds_the_window() {
        let small = Screen {
            name: "small".to_owned(),
            frame: frame(0.0, 0.0, 640.0, 480.0),
        };
        assert_eq!(
            Place::of(None, &[small], SIZES),
            Some(placed("small", frame(0.0, 0.0, 640.0, 480.0), false))
        );
    }

    #[test]
    fn no_screen_gives_no_place() {
        assert_eq!(Place::of(None, &[], SIZES), None);
    }
}
