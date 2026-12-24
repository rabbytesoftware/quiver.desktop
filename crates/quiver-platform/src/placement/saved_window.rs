use serde::{Deserialize, Serialize};

use super::Frame;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedWindow {
    pub screen: String,
    pub frame: Frame,
    pub maximized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SeenWindow {
    Free(Frame),
    Maximized(Frame),
    FullScreen,
}

impl SavedWindow {
    pub fn after(
        before: Option<Self>,
        screen: String,
        seen: SeenWindow,
    ) -> Option<Self> {
        match (seen, before) {
            (SeenWindow::Free(frame), _) => Some(Self {
                screen,
                frame,
                maximized: false,
            }),
            (SeenWindow::Maximized(_), Some(before)) if before.screen == screen => Some(Self {
                maximized: true,
                ..before
            }),
            (SeenWindow::Maximized(frame), _) => Some(Self {
                screen,
                frame,
                maximized: true,
            }),
            (SeenWindow::FullScreen, before) => before,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FREE: Frame = Frame {
        x: 40.0,
        y: 60.0,
        width: 900.0,
        height: 700.0,
    };
    const WHOLE: Frame = Frame {
        x: 0.0,
        y: 0.0,
        width: 1920.0,
        height: 1080.0,
    };

    fn saved(
        screen: &str,
        frame: Frame,
        maximized: bool,
    ) -> Option<SavedWindow> {
        Some(SavedWindow {
            screen: screen.to_owned(),
            frame,
            maximized,
        })
    }

    #[test]
    fn a_maximized_window_keeps_the_frame_it_goes_back_to() {
        let free = saved("a", FREE, false);
        let cases = [
            (
                "moved",
                None,
                SeenWindow::Free(FREE),
                saved("a", FREE, false),
            ),
            (
                "maximized",
                free.clone(),
                SeenWindow::Maximized(WHOLE),
                saved("a", FREE, true),
            ),
            (
                "maximized before anything was seen",
                None,
                SeenWindow::Maximized(WHOLE),
                saved("a", WHOLE, true),
            ),
            (
                "maximized on another screen",
                saved("b", FREE, false),
                SeenWindow::Maximized(WHOLE),
                saved("a", WHOLE, true),
            ),
            (
                "restored",
                saved("a", FREE, true),
                SeenWindow::Free(FREE),
                saved("a", FREE, false),
            ),
            ("full screen", free.clone(), SeenWindow::FullScreen, free),
            (
                "full screen from the start",
                None,
                SeenWindow::FullScreen,
                None,
            ),
        ];
        for (name, before, seen, wanted) in cases {
            assert_eq!(
                SavedWindow::after(before, "a".to_owned(), seen),
                wanted,
                "{name}"
            );
        }
    }
}
