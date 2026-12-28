use gpui::{fill, px, size, Bounds, Hitbox, MouseMoveEvent, Pixels, Window};

use crate::console::line_colours::LineColours;
use crate::console::panel::console_card::ConsoleCard;
use crate::console::panel::console_panel::ConsolePanel;
use crate::console::panel::console_shape::ConsoleShape;

pub(super) const EDGE: f32 = 2.0;

pub(super) struct LineWash {
    pub colours: LineColours,
    pub card: Option<ConsoleCard>,
}

impl LineWash {
    pub(super) fn paint(
        self,
        row: Bounds<Pixels>,
        pointed_at: &Hitbox,
        window: &mut Window,
    ) {
        let is_hovered = pointed_at.is_hovered(window);
        let wash = match is_hovered {
            true => self.colours.hover,
            false => self.colours.wash,
        };
        let edge = Bounds::new(row.origin, size(px(EDGE), row.size.height));
        let view = window.content_mask().bounds;
        let radius = px(ConsolePanel::INNER_RADIUS);
        let shape = self.card.map(|card| ConsoleShape::of(view, radius, &card));
        for (part, colour) in [(row, wash), (edge, self.colours.edge)] {
            match &shape {
                Some(shape) => shape.paint(part, colour, window),
                None => window.paint_quad(fill(part, colour)),
            }
        }
        draw_again_when_the_pointer_comes_or_goes(pointed_at.clone(), is_hovered, window);
    }
}

fn draw_again_when_the_pointer_comes_or_goes(
    row: Hitbox,
    was_hovered: bool,
    window: &mut Window,
) {
    let view = window.current_view();
    window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
        if phase.bubble() && row.is_hovered(window) != was_hovered {
            cx.notify(view);
        }
    });
}
