use gpui::{Bounds, Pixels, Point};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum MenuPlace {
    #[default]
    AtPointer,
    Under(Bounds<Pixels>),
}

impl MenuPlace {
    pub fn corner(self) -> Option<Point<Pixels>> {
        match self {
            Self::AtPointer => None,
            Self::Under(opener) => Some(opener.bottom_left()),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, size};

    use super::*;

    #[test]
    fn a_menu_of_a_button_begins_at_its_lower_left_corner() {
        let button = Bounds::new(point(px(6.0), px(40.0)), size(px(200.0), px(36.0)));
        assert_eq!(
            MenuPlace::Under(button).corner(),
            Some(point(px(6.0), px(76.0)))
        );
        assert_eq!(MenuPlace::AtPointer.corner(), None);
    }
}
