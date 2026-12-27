use gpui::prelude::*;
use gpui::{
    canvas, div, fill, px, App, Bounds, Corners, Div, Hsla, Interactivity, Length, Pixels,
    StyleRefinement, Window,
};
use quiver_theme::Radius;

use crate::loading::sheen::Sheen;
use crate::loading::sheen_clock::SheenClock;
use crate::motion::repeated::Repeated;
use crate::spinners::spinner_clock::wake;
use crate::style::active_quiver::ActiveQuiver;

const HIGHLIGHT_ON_LIGHT: f32 = 0.64;
const HIGHLIGHT_ON_DARK: f32 = 0.04;
const STRIP: Pixels = px(8.0);
const TOUCHING: Pixels = px(0.01);

#[derive(IntoElement)]
pub struct Skeleton {
    base: Div,
    corner: Pixels,
    wash: Option<Hsla>,
}

impl Skeleton {
    pub fn new(
        width: impl Into<Length>,
        height: impl Into<Length>,
    ) -> Self {
        Self {
            base: div()
                .relative()
                .flex_none()
                .w(width.into())
                .h(height.into()),
            corner: px(Radius::CONTROL),
            wash: None,
        }
    }

    pub(crate) fn wash(
        mut self,
        wash: Hsla,
    ) -> Self {
        self.wash = Some(wash);
        self
    }

    pub(crate) fn round(
        mut self,
        side: f32,
    ) -> Self {
        self.corner = px(side / 2.0);
        self
    }

    pub fn square(mut self) -> Self {
        self.corner = px(0.0);
        self
    }
}

impl Styled for Skeleton {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl InteractiveElement for Skeleton {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl RenderOnce for Skeleton {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let (quiver, corner) = (cx.quiver(), self.corner);
        let highlight = gpui::white().opacity(match quiver.is_dark() {
            true => HIGHLIGHT_ON_DARK,
            false => HIGHLIGHT_ON_LIGHT,
        });
        let sheen = Repeated::Sheen.goes_on(cx).then(|| {
            canvas(
                |_, _, _| (),
                move |block, (), window, cx| shine(block, corner, highlight, window, cx),
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
        });
        self.base
            .bg(self.wash.unwrap_or(quiver.palette.soft_strong))
            .rounded(corner)
            .children(sheen)
    }
}

fn shine(
    block: Bounds<Pixels>,
    corner: Pixels,
    highlight: Hsla,
    window: &mut Window,
    cx: &mut App,
) {
    if !window.content_mask().bounds.intersects(&block) {
        return;
    }
    let sheen = Sheen::at(SheenClock::elapsed(cx), window.viewport_size());
    for strip in strips_of(block) {
        for slope in sheen.slopes_at(strip.center().y) {
            let Some(seen) = slope.within(strip) else {
                continue;
            };
            let paint = fill(seen, slope.paint_on(seen, highlight));
            window.paint_quad(paint.corner_radii(corners_in(seen, block, corner)));
        }
    }
    wake(Repeated::Sheen, window.current_view(), cx);
}

fn strips_of(block: Bounds<Pixels>) -> impl Iterator<Item = Bounds<Pixels>> {
    let count = (block.size.height / STRIP).ceil().max(1.0);
    let height = block.size.height / count;
    (0..count as usize).map(move |index| {
        let mut strip = block;
        strip.origin.y += height * index as f32;
        strip.size.height = height;
        strip
    })
}

fn corners_in(
    seen: Bounds<Pixels>,
    block: Bounds<Pixels>,
    corner: Pixels,
) -> Corners<Pixels> {
    let near = |one: Pixels, other: Pixels| (one - other).abs() < TOUCHING;
    let (left, right) = (
        near(seen.left(), block.left()),
        near(seen.right(), block.right()),
    );
    let (top, bottom) = (
        near(seen.top(), block.top()),
        near(seen.bottom(), block.bottom()),
    );
    let radius = |is_corner: bool| match is_corner {
        true => corner,
        false => px(0.0),
    };
    Corners {
        top_left: radius(top && left),
        top_right: radius(top && right),
        bottom_right: radius(bottom && right),
        bottom_left: radius(bottom && left),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::Duration;

    use gpui::{point, size, Context, TestAppContext};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;
    use crate::motion::wanted_motion::WantedMotion;
    use crate::spinners::spinner_clock::STEP;

    const JUST_BEFORE: Duration = Duration::from_millis(1);

    const BLOCK: Bounds<Pixels> = Bounds {
        origin: point(px(10.0), px(20.0)),
        size: size(px(100.0), px(20.0)),
    };

    struct Host {
        draws: Rc<Cell<usize>>,
    }

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            self.draws.set(self.draws.get() + 1);
            let (width, height) = (BLOCK.size.width, BLOCK.size.height);
            div().children([Skeleton::new(width, height), Skeleton::new(width, height)])
        }
    }

    #[gpui::test]
    fn the_band_is_drawn_once_a_step_or_never_when_less_motion_is_wanted(cx: &mut TestAppContext) {
        let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
        cx.update(|cx| crate::install(cx, Mode::Light, Backing::Opaque, &tokens));
        for (wanted, expected) in [(WantedMotion::Full, 1), (WantedMotion::Reduced, 0)] {
            cx.update(|cx| wanted.install(cx));
            let draws = Rc::new(Cell::new(0));
            let (_, cx) = cx.add_window_view(|_, _| Host {
                draws: Rc::clone(&draws),
            });
            draws.set(0);
            cx.executor().advance_clock(STEP - JUST_BEFORE);
            assert_eq!(draws.get(), 0, "{wanted:?}");
            cx.executor().advance_clock(JUST_BEFORE);
            assert_eq!(draws.get(), expected, "{wanted:?}");
            cx.update(|window, _| window.remove_window());
        }
    }

    #[test]
    fn the_strips_of_a_block_fill_it() {
        let strips: Vec<_> = strips_of(BLOCK).collect();
        assert_eq!(strips.len(), 3);
        assert_eq!(strips[0].top(), BLOCK.top());
        assert!((strips[2].bottom() - BLOCK.bottom()).abs() < px(0.01));
        assert!(strips.iter().all(|strip| strip.size.height <= STRIP));
    }

    #[test]
    fn the_band_is_round_only_in_the_corners_of_its_block() {
        let round = px(Radius::CONTROL);
        let strips: Vec<_> = strips_of(BLOCK).collect();
        let wanted = Corners {
            top_left: round,
            top_right: round,
            ..Corners::default()
        };
        assert_eq!(corners_in(strips[0], BLOCK, round), wanted);
        assert_eq!(corners_in(strips[1], BLOCK, round), Corners::default());
        let square = corners_in(strips[0], BLOCK, px(0.0));
        assert_eq!(square, Corners::default());
        let mut middle = strips[0];
        middle.origin.x += px(30.0);
        middle.size.width = px(40.0);
        assert_eq!(corners_in(middle, BLOCK, round), Corners::default());
    }
}
