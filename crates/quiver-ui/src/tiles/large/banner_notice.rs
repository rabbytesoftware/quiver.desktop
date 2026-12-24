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

const LINE: f32 = 1.45;
const LINES: usize = 2;
const GAP: f32 = 10.0;
const ICON: f32 = 14.0;

#[derive(IntoElement)]
pub struct BannerNotice {
    id: ElementId,
    line: SharedString,
    size: f32,
    ink: Hsla,
    action: Option<(SharedString, ClickFn)>,
    close: Option<(SharedString, ClickFn)>,
}

impl BannerNotice {
    pub fn new(
        id: impl Into<ElementId>,
        line: impl Into<SharedString>,
        size: f32,
        ink: Hsla,
    ) -> Self {
        Self {
            id: id.into(),
            line: line.into(),
            size,
            ink,
            action: None,
            close: None,
        }
    }

    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(act)));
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
            .max_lines(LINES);
        let line = div()
            .id(child_id(&self.id, "line"))
            .relative()
            .min_w_0()
            .child(words)
            .child(probe(
                self.id.to_string(),
                Kind::Text,
                self.line.clone(),
                true,
                "",
            ))
            .tip(tooltip(self.line.clone()));
        let action = self.action.take().map(|(label, act)| {
            self.pressed("action", label.clone(), act, window, cx)
                .text_size(px(size))
                .text_color(ink)
                .font_weight(FontWeight::SEMIBOLD)
                .underline()
                .child(label)
        });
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
            .children(action)
            .children(close)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{white, Context, Modifiers, TestAppContext};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    const SIZE: f32 = 14.0;

    struct Shown(Rc<RefCell<Vec<&'static str>>>);

    impl Render for Shown {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let (acted, closed) = (self.0.clone(), self.0.clone());
            BannerNotice::new("notice", "It failed", SIZE, white())
                .action("Install anyway", move |_, _, _| {
                    acted.borrow_mut().push("action")
                })
                .on_close("Close", move |_, _, _| closed.borrow_mut().push("close"))
        }
    }

    #[gpui::test]
    fn its_action_and_its_cross_can_be_pressed(cx: &mut TestAppContext) {
        let (mode, backing) = (Mode::Light, Backing::Opaque);
        cx.update(|cx| crate::install(cx, mode, backing, &Tokens::neutral(mode, backing)));
        let pressed = Rc::<RefCell<Vec<&'static str>>>::default();
        let heard = pressed.clone();
        let (_, window) = cx.add_window_view(move |_, _| Shown(heard));
        for button in ["notice.action", "notice.close"] {
            let bounds = window.debug_bounds(button).unwrap();
            window.simulate_click(bounds.center(), Modifiers::none());
        }
        assert_eq!(*pressed.borrow(), ["action", "close"]);
    }
}
