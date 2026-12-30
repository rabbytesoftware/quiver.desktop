use gpui::prelude::*;
use gpui::{canvas, div, px, AnyElement, App, ElementId, Pixels, Window};

use crate::console::panel::console_card::ConsoleCard;
use crate::console::panel::console_shape::ConsoleShape;
use crate::console::panel::console_stage::ConsoleStage;
use crate::console::panel::out_of_reach::OutOfReach;
use crate::style::active_quiver::ActiveQuiver;

const BORDER: f32 = 1.0;

#[derive(IntoElement)]
pub struct ConsolePanel {
    id: ElementId,
    card: ConsoleCard,
    stage: ConsoleStage,
    children: Vec<AnyElement>,
}

impl ConsolePanel {
    pub const HEIGHT: f32 = 340.0;
    pub(super) const RADIUS: f32 = 12.0;
    pub(in crate::console) const INNER_RADIUS: f32 = Self::RADIUS - BORDER;

    pub fn new(
        id: impl Into<ElementId>,
        card: ConsoleCard,
        stage: ConsoleStage,
    ) -> Self {
        Self {
            id: id.into(),
            card,
            stage,
            children: Vec::new(),
        }
    }

    fn lowered(
        &self,
        scale: f32,
    ) -> Pixels {
        let hidden = self.card.console_height() * (1.0 - self.stage.shown);
        px((f32::from(hidden) * scale).round() / scale)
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
        let lowered = self.lowered(window.scale_factor());
        self.card
            .hide_its_foot_under(self.card.console_height() - lowered);
        let sheet = div()
            .absolute()
            .top(lowered)
            .left_0()
            .right_0()
            .h_full()
            .flex()
            .flex_col()
            .pt(px(BORDER))
            .child(ground(self.card, cx))
            .children(self.children);
        let sheet = match self.stage.is_leaving {
            true => OutOfReach(sheet.into_any_element()).into_any_element(),
            false => sheet.occlude().into_any_element(),
        };
        div()
            .id(self.id)
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h(px(Self::HEIGHT))
            .max_h_full()
            .overflow_hidden()
            .child(sheet)
    }
}

fn ground(
    card: ConsoleCard,
    cx: &App,
) -> impl IntoElement {
    let palette = cx.quiver().palette;
    canvas(
        |_, _, _| (),
        move |sheet, (), window, _| {
            let shape = ConsoleShape::of(sheet, px(ConsolePanel::RADIUS), &card);
            shape.paint_whole(palette.console, (px(BORDER), palette.line), window);
        },
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests {
    use gpui::{size, Context, Corners, TestAppContext};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;
    use crate::style::install::install;

    #[derive(Default)]
    struct Page(ConsoleCard);

    impl Render for Page {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let inside = div().debug_selector(|| "inside".into()).flex_1();
            let card = self.0.rounded(Corners::all(px(14.0)));
            let measured = card.measured();
            let panel = ConsolePanel::new("panel", card, ConsoleStage::OPEN).child(inside);
            div().size_full().child(measured).child(panel)
        }
    }

    #[gpui::test]
    fn a_console_stands_at_the_foot_of_its_page_and_is_never_higher_than_it(
        cx: &mut TestAppContext
    ) {
        let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
        cx.update(|cx| install(cx, Mode::Light, Backing::Opaque, &tokens));
        let (_, cx) = cx.add_window_view(|_, _| Page::default());
        for (page, wanted) in [(800.0, ConsolePanel::HEIGHT), (200.0, 200.0)] {
            cx.simulate_resize(size(px(600.0), px(page)));
            let inside = cx.debug_bounds("inside").unwrap();
            assert_eq!(inside.bottom(), px(page));
            assert_eq!(inside.size.height, px(wanted - 1.0));
        }
    }
}
