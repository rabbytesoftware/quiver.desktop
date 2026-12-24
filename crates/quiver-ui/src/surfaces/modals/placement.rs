use gpui::prelude::*;
use gpui::{div, relative, AnyElement, Div};

const ROOM_ABOVE: f32 = 1.0;
const ROOM_BELOW: f32 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Placement {
    Dialog,
    Right,
    Left,
    Top,
    Bottom,
}

impl Placement {
    pub(crate) fn placed(
        self,
        screen: Div,
        popup: AnyElement,
    ) -> Div {
        match self {
            Self::Dialog => screen
                .flex_col()
                .items_center()
                .child(spacer(ROOM_ABOVE))
                .child(centred(popup))
                .child(spacer(ROOM_BELOW)),
            Self::Right => screen.justify_end().child(popup),
            Self::Left => screen.justify_start().child(popup),
            Self::Top => screen.flex_col().justify_start().child(popup),
            Self::Bottom => screen.flex_col().justify_end().child(popup),
        }
    }
}

fn centred(popup: AnyElement) -> Div {
    div()
        .w_full()
        .flex()
        .justify_center()
        .min_h_0()
        .child(popup)
}

fn spacer(share: f32) -> Div {
    let mut spacer = div().flex_basis(relative(0.0)).w_full().min_h_0();
    spacer.style().flex_grow = Some(share);
    spacer
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, size, Bounds, Context, TestAppContext, Window};

    use super::*;

    struct Host(Placement);

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let popup = div()
                .debug_selector(|| "popup".into())
                .w(px(100.0))
                .h(px(80.0));
            let screen = div().flex().size_full();
            self.0.placed(screen, popup.into_any_element())
        }
    }

    #[gpui::test]
    fn a_popup_stands_where_its_placement_says(cx: &mut TestAppContext) {
        let cases = [
            (Placement::Dialog, (150.0, 80.0)),
            (Placement::Right, (300.0, 0.0)),
            (Placement::Left, (0.0, 0.0)),
            (Placement::Top, (0.0, 0.0)),
            (Placement::Bottom, (0.0, 320.0)),
        ];
        for (placement, (x, y)) in cases {
            let (_, cx) = cx.add_window_view(|_, _| Host(placement));
            cx.simulate_resize(size(px(400.0), px(400.0)));
            let wanted = Bounds::new(point(px(x), px(y)), size(px(100.0), px(80.0)));
            assert_eq!(cx.debug_bounds("popup"), Some(wanted), "{placement:?}");
        }
    }
}
