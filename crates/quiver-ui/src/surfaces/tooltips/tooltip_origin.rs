use gpui::{point, px, Bounds, Pixels, Point, Size};

const GAP: f32 = 6.0;
const WINDOW_MARGIN: f32 = 4.0;

pub(crate) fn tooltip_origin(
    anchor: Bounds<Pixels>,
    popup: Size<Pixels>,
    window: Size<Pixels>,
) -> Point<Pixels> {
    let margin = px(WINDOW_MARGIN);
    let above = anchor.top() - px(GAP) - popup.height;
    let top = if above < margin {
        anchor.bottom() + px(GAP)
    } else {
        above
    };
    let furthest = (window.width - margin - popup.width).max(margin);
    point(anchor.left().clamp(margin, furthest), top)
}

#[cfg(test)]
mod tests {
    use gpui::size;

    use super::*;

    #[test]
    fn a_tooltip_never_lies_on_what_it_names_and_stays_in_the_window() {
        let (popup, window) = (size(px(100.0), px(36.0)), size(px(400.0), px(300.0)));
        for (name, x, y, wanted) in [
            ("room above", 50.0, 200.0, (50.0, 158.0)),
            ("just room above", 50.0, 46.0, (50.0, 4.0)),
            ("no room above", 50.0, 45.0, (50.0, 79.0)),
            ("at the right edge", 380.0, 200.0, (296.0, 158.0)),
            ("at the left edge", 0.0, 8.0, (4.0, 42.0)),
        ] {
            let anchor = Bounds::new(point(px(x), px(y)), size(px(28.0), px(28.0)));
            let wanted = point(px(wanted.0), px(wanted.1));
            assert_eq!(tooltip_origin(anchor, popup, window), wanted, "{name}");
        }
    }
}
