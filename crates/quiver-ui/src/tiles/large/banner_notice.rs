use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, ClickEvent, Div, ElementId, FontWeight, Hsla, SharedString, Window};
use quiver_theme::Radius;

use crate::inspect::{probe, Kind};
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::focus::focus_of_meaning;
use crate::style::focus_ring::FocusRing;
use crate::style::ids::child_id;
use crate::style::pressable::{ClickFn, Pressable};
use crate::surfaces::tooltips::tip::tooltip;
use crate::surfaces::tooltips::tip_ext::TipExt;
use crate::text::tracked_text::TrackedText;
use crate::text::wrapped_text::wrapping_box;
use crate::tiles::large::large_card::DESCRIPTION_LINES;

const LINE: f32 = 1.45;
const GAP: f32 = 10.0;
const ICON: f32 = 14.0;

#[derive(IntoElement)]
pub struct BannerNotice {
    id: ElementId,
    line: SharedString,
    whole: SharedString,
    size: f32,
    ink: Hsla,
    close: Option<(SharedString, ClickFn)>,
}

impl BannerNotice {
    pub fn new(
        id: impl Into<ElementId>,
        line: impl Into<SharedString>,
        size: f32,
        ink: Hsla,
    ) -> Self {
        let line = line.into();
        Self {
            id: id.into(),
            whole: line.clone(),
            line,
            size,
            ink,
            close: None,
        }
    }

    pub fn whole(
        mut self,
        line: impl Into<SharedString>,
    ) -> Self {
        self.whole = line.into();
        self
    }

    pub fn on_close(
        mut self,
        label: impl Into<SharedString>,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.close = Some((label.into(), Rc::new(act)));
        self
    }

    fn pressed(
        &self,
        part: &'static str,
        label: SharedString,
        act: ClickFn,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Stateful<Div> {
        let reported = format!("{}.{part}", self.id);
        let pressable = Pressable {
            id: ElementId::from(SharedString::from(reported.clone())),
            enabled: true,
            ring: FocusRing::around(self.ink, Radius::BADGE, 0.0),
            on_click: Some(act),
        };
        let focus = focus_of_meaning(&pressable.id, &label, window, cx);
        let (element, ring) = pressable.apart_through(&focus, window, cx);
        element
            .children(ring)
            .flex()
            .flex_none()
            .items_center()
            .h(px(LINE * self.size))
            .child(probe(reported, Kind::Button, label, true, ""))
    }
}

impl RenderOnce for BannerNotice {
    fn render(
        mut self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let (size, ink) = (self.size, self.ink);
        let words = TrackedText::new(self.line.clone(), size, LINE * size, 0.0, ink)
            .weight(FontWeight::MEDIUM)
            .max_lines(DESCRIPTION_LINES);
        let [selector, painted] = ["line", "words"].map(|part| format!("{}.{part}", self.id));
        let line = wrapping_box()
            .id(child_id(&self.id, "line"))
            .debug_selector(move || selector)
            .relative()
            .child(wrapping_box().debug_selector(move || painted).child(words))
            .child(probe(
                self.id.to_string(),
                Kind::Text,
                self.whole.clone(),
                true,
                "",
            ))
            .tip(tooltip(self.whole.clone()));
        let close = self.close.take().map(|(label, act)| {
            self.pressed("close", label.clone(), act, window, cx)
                .child(Icon::new(IconName::X).size(ICON).color(ink))
                .tip(tooltip(label))
        });
        div()
            .flex()
            .items_start()
            .gap(px(GAP))
            .child(line)
            .children(close)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use gpui::{white, Context, Modifiers, Pixels, TestAppContext, VisualTestContext};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    const SIZE: f32 = 14.0;

    const LONG: &str =
        "Couldn't install Factorio Headless: factorio.tar.gz: No space left on device";
    const LONGER: &str = "Couldn't install Factorio Headless: factorio.tar.gz: No space left on \
        device, and what was already there could not be taken away again either";
    const NARROW: f32 = 300.0;
    const SCALE: f32 = 2.0;

    fn high(rows: usize) -> Pixels {
        let height = LINE * SIZE * rows as f32;
        px((height * SCALE).round() / SCALE)
    }

    struct Shown {
        line: &'static str,
        closed: Rc<Cell<usize>>,
    }

    impl Render for Shown {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let closed = self.closed.clone();
            let notice = BannerNotice::new("notice", self.line, SIZE, white())
                .on_close("Close", move |_, _, _| closed.set(closed.get() + 1));
            div().w(px(NARROW)).child(notice)
        }
    }

    fn shown<'a>(
        line: &'static str,
        closed: &Rc<Cell<usize>>,
        cx: &'a mut TestAppContext,
    ) -> &'a mut VisualTestContext {
        let (mode, backing) = (Mode::Light, Backing::Opaque);
        cx.update(|cx| crate::install(cx, mode, backing, &Tokens::neutral(mode, backing)));
        let closed = closed.clone();
        let (_, window) = cx.add_window_view(move |_, _| Shown { line, closed });
        window
    }

    #[gpui::test]
    fn a_long_line_wraps_into_the_room_of_a_description_beside_its_cross(cx: &mut TestAppContext) {
        let closed = Rc::default();
        let mut sizes = |line| {
            let window = shown(line, &closed, cx);
            let mut size = |part| window.debug_bounds(part).unwrap().size;
            (size("notice.line").height, size("notice.close"))
        };
        let (row, cross) = sizes("It failed");
        assert_eq!(row, high(1));
        for line in [LONG, LONGER] {
            assert_eq!(sizes(line), (high(DESCRIPTION_LINES), cross), "{line}");
        }
    }

    #[gpui::test]
    fn its_cross_can_be_pressed(cx: &mut TestAppContext) {
        let closed = Rc::default();
        let window = shown("It failed", &closed, cx);
        let bounds = window.debug_bounds("notice.close").unwrap();
        window.simulate_click(bounds.center(), Modifiers::none());
        assert_eq!(closed.get(), 1);
    }
}
