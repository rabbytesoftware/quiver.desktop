use std::rc::Rc;

use gpui::prelude::*;
use gpui::{px, App, ClickEvent, ElementId, FontWeight, SharedString, Window};
use quiver_theme::Radius;

use crate::inspect::{probe, Kind};
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable};
use crate::text::words::words;

const HEIGHT: f32 = 36.0;
const PADDING: f32 = 8.0;
const GAP: f32 = 8.0;
const ICON: f32 = 16.0;
const TEXT: f32 = 14.0;

#[derive(IntoElement)]
pub struct SectionRow {
    id: ElementId,
    icon: IconName,
    title: SharedString,
    is_selected: bool,
    on_click: ClickFn,
}

impl SectionRow {
    pub fn new(
        id: impl Into<ElementId>,
        icon: IconName,
        title: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            title: title.into(),
            is_selected: false,
            on_click: Rc::new(on_click),
        }
    }

    pub fn selected(
        mut self,
        is_selected: bool,
    ) -> Self {
        self.is_selected = is_selected;
        self
    }
}

impl RenderOnce for SectionRow {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let (icon, state) = match self.is_selected {
            true => (palette.foreground, "selected"),
            false => (palette.muted_foreground, ""),
        };
        let title = self.title.clone();
        let reported = probe(self.id.to_string(), Kind::Tab, title, true, state);
        let over = PointerGlide::over(&self.id, Pace::CONTROL_HOVER, window, cx);
        let pressable = Pressable {
            id: self.id,
            enabled: true,
            ring: FocusRing::around(palette.tint, Radius::CONTROL, 0.0),
            on_click: Some(self.on_click),
        };
        let row = pressable
            .element(window, cx)
            .flex()
            .items_center()
            .gap(px(GAP))
            .h(px(HEIGHT))
            .px(px(PADDING))
            .rounded(px(Radius::CONTROL))
            .text_size(px(TEXT))
            .child(Icon::new(self.icon).size(ICON).color(icon))
            .child(words(self.title))
            .child(over.watcher())
            .child(reported);
        if self.is_selected {
            return row
                .bg(palette.soft_strong)
                .font_weight(FontWeight::SEMIBOLD);
        }
        row.bg(over.wash(palette.soft))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use gpui::{div, Context, KeyUpEvent, Keystroke, Modifiers, TestAppContext};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    const ROW: &str = "row";

    struct Shown(Rc<Cell<usize>>);

    impl Render for Shown {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let turned = self.0.clone();
            let row = SectionRow::new(ROW, IconName::Gear, "Variables", move |_, _, _| {
                turned.set(turned.get() + 1);
            });
            div().child(row)
        }
    }

    #[gpui::test]
    fn a_press_and_the_keyboard_both_turn_to_it(cx: &mut TestAppContext) {
        let (mode, backing) = (Mode::Light, Backing::Opaque);
        cx.update(|cx| crate::install(cx, mode, backing, &Tokens::neutral(mode, backing)));
        let turned = Rc::new(Cell::new(0));
        let counted = turned.clone();
        let (_, window) = cx.add_window_view(move |_, _| Shown(counted));
        let row = window.debug_bounds(ROW).unwrap();
        window.simulate_click(row.center(), Modifiers::none());
        assert_eq!(turned.get(), 1);
        window.update(|window, _| {
            window.blur();
            window.focus_next();
        });
        window.run_until_parked();
        for (key, turns) in [("enter", 2), ("space", 3)] {
            window.simulate_keystrokes(key);
            let keystroke = Keystroke::parse(key).unwrap();
            window.simulate_event(KeyUpEvent { keystroke });
            assert_eq!(turned.get(), turns, "{key}");
        }
    }
}
