use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Corners, ElementId, Pixels, Window};

use crate::motion::glide::entered;
use crate::motion::pace::Pace;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::style::ids::child_id;

const RADIUS: f32 = 12.0;
const BORDER: f32 = 1.0;
const RISE: f32 = 24.0;
const PACE: Pace = Pace::spring(320);

#[derive(IntoElement)]
pub struct ConsolePanel {
    id: ElementId,
    corners: Corners<Pixels>,
    children: Vec<AnyElement>,
}

impl ConsolePanel {
    pub const HEIGHT: f32 = 340.0;
    pub const INNER_RADIUS: f32 = RADIUS - BORDER;

    pub fn new(
        id: impl Into<ElementId>,
        corners: Corners<Pixels>,
    ) -> Self {
        Self {
            id: id.into(),
            corners,
            children: Vec::new(),
        }
    }
}

impl ParentElement for ConsolePanel {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ConsolePanel {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let entrance = child_id(&self.id, "entrance");
        let entered = entered(entrance, PACE, window, cx);
        div()
            .id(self.id)
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(-RISE * (1.0 - entered)))
            .opacity(entered.min(1.0))
            .h(px(Self::HEIGHT))
            .max_h_full()
            .occlude()
            .flex()
            .flex_col()
            .border_t(px(BORDER))
            .border_color(palette.line)
            .bg(palette.console)
            .rounded_t(px(RADIUS))
            .rounded_bl(self.corners.bottom_left)
            .rounded_br(self.corners.bottom_right)
            .shadow(elevation::console())
            .children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{size, Context, TestAppContext};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;
    use crate::style::install::install;

    struct Page;

    impl Render for Page {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let inside = div().debug_selector(|| "inside".into()).flex_1();
            let panel = ConsolePanel::new("panel", Corners::all(px(14.0))).child(inside);
            div().size_full().child(panel)
        }
    }

    #[gpui::test]
    fn a_console_comes_up_to_the_foot_of_its_page_and_is_never_higher_than_it(
        cx: &mut TestAppContext
    ) {
        let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
        cx.update(|cx| install(cx, Mode::Light, Backing::Opaque, &tokens));
        let (_, cx) = cx.add_window_view(|_, _| Page);
        cx.executor().advance_clock(PACE.span);
        for (page, wanted) in [(800.0, ConsolePanel::HEIGHT), (200.0, 200.0)] {
            cx.simulate_resize(size(px(600.0), px(page)));
            let inside = cx.debug_bounds("inside").unwrap();
            assert_eq!(inside.bottom(), px(page));
            assert_eq!(inside.size.height, px(wanted - 1.0));
        }
    }
}
