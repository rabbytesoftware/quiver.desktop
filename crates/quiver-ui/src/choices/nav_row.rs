use std::rc::Rc;

use gpui::prelude::*;
use gpui::{px, App, ClickEvent, ElementId, FontWeight, Hsla, SharedString, Window};
use quiver_theme::Radius;

use crate::inspect::{probe, Kind};
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::palette::Palette;
use crate::style::pressable::{ClickFn, Pressable};
use crate::text::words::words;

const HEIGHT: f32 = 30.0;
const PADDING: f32 = 8.0;
const GAP: f32 = 8.0;
const TEXT: f32 = 13.0;

#[derive(IntoElement)]
pub struct NavRow {
    id: ElementId,
    on_click: ClickFn,
    icon: IconName,
    label: SharedString,
    is_selected: bool,
}

impl NavRow {
    pub fn new(
        id: impl Into<ElementId>,
        icon: IconName,
        label: impl Into<SharedString>,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            on_click: Rc::new(act),
            icon,
            label: label.into(),
            is_selected: false,
        }
    }

    pub fn selected(
        mut self,
        is_selected: bool,
    ) -> Self {
        self.is_selected = is_selected;
        self
    }

    fn state(&self) -> &'static str {
        match self.is_selected {
            true => "selected",
            false => "",
        }
    }

    fn icon_ink(
        &self,
        palette: &Palette,
    ) -> Hsla {
        match self.is_selected {
            true => palette.foreground,
            false => palette.muted_foreground,
        }
    }
}

impl RenderOnce for NavRow {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let (wash, chosen) = (palette.soft, palette.soft_strong);
        let (icon, state) = (self.icon_ink(&palette), self.state());
        let said = self.id.to_string();
        let over = PointerGlide::over(&self.id, Pace::CONTROL_HOVER, window, cx);
        let row = Pressable {
            id: self.id,
            enabled: true,
            ring: FocusRing::around(palette.tint, Radius::CONTROL, 0.0),
            on_click: Some(self.on_click),
        };
        row.element(window, cx)
            .flex()
            .items_center()
            .gap(px(GAP))
            .h(px(HEIGHT))
            .px(px(PADDING))
            .rounded(px(Radius::CONTROL))
            .text_size(px(TEXT))
            .text_color(palette.foreground)
            .when(!self.is_selected, |row| row.bg(over.wash(wash)))
            .when(self.is_selected, |row| {
                row.bg(chosen).font_weight(FontWeight::SEMIBOLD)
            })
            .child(Icon::new(self.icon).color(icon))
            .child(words(self.label.clone()))
            .child(over.watcher())
            .child(probe(said, Kind::Tab, self.label, true, state))
    }
}

#[cfg(test)]
mod tests {
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    #[test]
    fn the_selected_row_says_so_and_has_a_strong_icon() {
        let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
        let palette = Palette::of(&tokens);
        for (is_selected, state, ink) in [
            (true, "selected", palette.foreground),
            (false, "", palette.muted_foreground),
        ] {
            let row = NavRow::new("row", IconName::Gear, "General", |_, _, _| {});
            let row = row.selected(is_selected);
            assert_eq!((row.state(), row.icon_ink(&palette)), (state, ink));
        }
    }
}
