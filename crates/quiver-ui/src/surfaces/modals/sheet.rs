use gpui::prelude::*;
use gpui::{
    div, px, relative, AnyElement, App, ElementId, FontWeight, MouseButton, StyleRefinement, Window,
};
use quiver_theme::Radius;

use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::style::ids::child_id;
use crate::style::palette::Palette;
use crate::style::parts::part;
use crate::style::style_merge;
use crate::surfaces::edge::Edge;
use crate::surfaces::layers::level_edge::LevelEdge;
use crate::surfaces::modals::close_button::{close_button, in_the_corner};
use crate::surfaces::modals::dismissal::Dismissal;
use crate::surfaces::modals::entrance::Entrance;
use crate::surfaces::modals::modal_layer::{popup_focus, ModalLayer};
use crate::surfaces::modals::sheet_side::SheetSide;
use crate::surfaces::modals::sheet_variant::SheetVariant;
use crate::surfaces::modals::tab_keys::keep_tab_inside;

const WIDTH: f32 = 448.0;
const ROOM_BESIDE: f32 = 48.0;
const CLOSE: f32 = 8.0;
const INSET: f32 = 16.0;
const BORDER: f32 = 1.0;
const PART_PADDING: f32 = 24.0;
const PART_GAP: f32 = 8.0;
const TITLE_TEXT: f32 = 20.0;
const DESCRIPTION_TEXT: f32 = 14.0;
const FOOTER_PADDING_Y: f32 = 16.0;
const FOOTER_WASH: f32 = 0.72;

#[derive(IntoElement)]
pub struct Sheet {
    id: ElementId,
    is_open: bool,
    side: SheetSide,
    variant: SheetVariant,
    has_close: bool,
    dismissal: Dismissal,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Sheet {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            is_open: false,
            side: SheetSide::Right,
            variant: SheetVariant::Default,
            has_close: true,
            dismissal: Dismissal::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn open(
        mut self,
        is_open: bool,
    ) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn side(
        mut self,
        side: SheetSide,
    ) -> Self {
        self.side = side;
        self
    }

    pub fn variant(
        mut self,
        variant: SheetVariant,
    ) -> Self {
        self.variant = variant;
        self
    }

    pub fn show_close(
        mut self,
        has_close: bool,
    ) -> Self {
        self.has_close = has_close;
        self
    }

    pub fn on_dismiss(
        mut self,
        act: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.dismissal = Dismissal::new(act);
        self
    }
}

impl Styled for Sheet {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Sheet {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Sheet {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        if !self.is_open {
            return div().into_any_element();
        }
        let palette = cx.quiver().palette;
        let focus = popup_focus(&self.id, window, cx);
        let is_inset = self.variant == SheetVariant::Inset;
        let width = (f32::from(window.viewport_size().width) - ROOM_BESIDE).min(WIDTH);
        let key = self.id.to_string();
        let close = self
            .has_close
            .then(|| in_the_corner(close_button(&self.id, &self.dismissal), CLOSE, CLOSE));
        let popup = keep_tab_inside(div().id(child_id(&self.id, "popup")), &focus)
            .debug_selector(move || key)
            .track_focus(&focus)
            .relative()
            .flex()
            .flex_col()
            .min_h_0()
            .min_w_0()
            .bg(palette.card)
            .text_color(palette.foreground)
            .border_color(palette.line)
            .shadow(elevation::dialog())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(self.dismissal.on_escape());
        let mut popup = self
            .side
            .sized(popup, width)
            .when(is_inset, |popup| {
                popup.rounded(px(Radius::POPOVER)).border(px(BORDER))
            })
            .child(edge(self.variant, &palette))
            .children(LevelEdge::around(self.children))
            .children(close);
        style_merge::apply(popup.style(), &self.style);
        let inset = match is_inset {
            true => INSET,
            false => 0.0,
        };
        let layer = ModalLayer {
            id: self.id,
            placement: self.side.placement(),
            inset,
            entrance: Entrance::Fading,
            popup: popup.into_any_element(),
            dismissal: self.dismissal,
            first: None,
        };
        layer.into_element(window, cx)
    }
}

fn edge(
    variant: SheetVariant,
    palette: &Palette,
) -> Edge {
    match variant {
        SheetVariant::Default => Edge::around(palette.line, 0.0),
        SheetVariant::Inset => Edge::around(palette.line, Radius::POPOVER).outside_a_border(BORDER),
    }
}

part!(SheetHeader, |_p, d| d
    .flex()
    .flex_col()
    .gap(px(PART_GAP))
    .p(px(PART_PADDING)));

part!(SheetTitle, |p, d| d
    .text_size(px(TITLE_TEXT))
    .font_weight(FontWeight::SEMIBOLD)
    .line_height(relative(1.))
    .text_color(p.foreground));

part!(SheetDescription, |p, d| d
    .text_size(px(DESCRIPTION_TEXT))
    .text_color(p.muted_foreground));

part!(SheetPanel, |_p, d| d.p(px(PART_PADDING)).flex_1().min_h_0());

part!(SheetFooter, |p, d| d
    .flex()
    .justify_end()
    .gap(px(PART_GAP))
    .px(px(PART_PADDING))
    .py(px(FOOTER_PADDING_Y))
    .border_t_1()
    .border_color(p.line)
    .bg(p.soft_strong.opacity(FOOTER_WASH)));
