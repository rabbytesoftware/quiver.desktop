use gpui::{Bounds, ClickEvent, Pixels, Point};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum MenuPlace {
    #[default]
    AtPointer,
    Under(Bounds<Pixels>),
}

impl MenuPlace {
    pub fn of(click: &ClickEvent) -> Self {
        match click {
            ClickEvent::Mouse(_) => Self::AtPointer,
            ClickEvent::Keyboard(pressed) => Self::Under(pressed.bounds),
        }
    }

    pub fn corner(self) -> Option<Point<Pixels>> {
        match self {
            Self::AtPointer => None,
            Self::Under(opener) => Some(opener.bottom_left()),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, size, KeyboardClickEvent, MouseClickEvent};

    use super::*;

    #[test]
    fn a_key_opens_a_menu_under_what_has_the_focus_and_a_click_at_the_pointer() {
        let bounds = Bounds::new(point(px(6.0), px(40.0)), size(px(200.0), px(36.0)));
        let pressed = KeyboardClickEvent {
            bounds,
            ..KeyboardClickEvent::default()
        };
        let by_key = MenuPlace::of(&ClickEvent::Keyboard(pressed));
        assert_eq!(by_key, MenuPlace::Under(bounds));
        assert_eq!(by_key.corner(), Some(point(px(6.0), px(76.0))));
        let by_mouse = MenuPlace::of(&ClickEvent::Mouse(MouseClickEvent::default()));
        assert_eq!((by_mouse, by_mouse.corner()), (MenuPlace::AtPointer, None));
    }
}
