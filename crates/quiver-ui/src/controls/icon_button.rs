use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, transparent_black, AnyElement, App, ClickEvent, Corners, Div, ElementId, Hsla, Pixels,
    Stateful, Window,
};
use quiver_theme::Radius;

use crate::controls::button_look::{BannerRole, ButtonTone, Face};
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::elevation;
use crate::style::palette::Palette;
use crate::style::pressable::{ClickFn, FocusRing, Pressable};
use crate::style::theme::ActiveQuiver;
use crate::surfaces::tooltip::Tip;

const OFF_OPACITY: f32 = 0.3;
const SEAM: Pixels = px(1.0);
const SEAM_OPACITY: f32 = 0.14;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum IconButtonLook {
    #[default]
    Header,
    Dialog,
    Corner,
    Banner(BannerRole, Hsla),
}

struct Shape {
    side: f32,
    icon: f32,
    radius: f32,
    border: f32,
}

impl IconButtonLook {
    fn shape(self) -> Shape {
        let [side, icon, radius, border] = match self {
            Self::Header => [28.0, 16.0, Radius::ROW, 0.0],
            Self::Dialog => [28.0, 16.0, Radius::CONTROL, 0.0],
            Self::Corner => [24.0, 12.0, Radius::BADGE, 0.0],
            Self::Banner(..) => [44.0, 18.0, Radius::CONTROL, 1.0],
        };
        Shape {
            side,
            icon,
            radius,
            border,
        }
    }

    fn faces(
        self,
        palette: &Palette,
    ) -> (Face, Face) {
        let rest = Face {
            background: transparent_black(),
            text: palette.foreground,
            line: transparent_black(),
        };
        let filled = |background| Face { background, ..rest };
        match self {
            Self::Header => (rest, filled(palette.soft_strong)),
            Self::Dialog => (rest, rest),
            Self::Corner => (filled(palette.card), filled(palette.card)),
            Self::Banner(role, ink) => {
                let look = ButtonTone::Banner(role, ink).look(palette);
                (look.rest, look.hover)
            }
        }
    }
}

#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: IconName,
    look: IconButtonLook,
    is_selected: bool,
    is_disabled: bool,
    is_attached: bool,
    on_click: Option<ClickFn>,
    tooltip: Option<Tip>,
    children: Vec<AnyElement>,
}

impl IconButton {
    pub fn new(
        id: impl Into<ElementId>,
        icon: IconName,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            look: IconButtonLook::default(),
            is_selected: false,
            is_disabled: false,
            is_attached: false,
            on_click: None,
            tooltip: None,
            children: Vec::new(),
        }
    }

    pub fn look(
        mut self,
        look: IconButtonLook,
    ) -> Self {
        self.look = look;
        self
    }

    pub fn selected(
        mut self,
        is_selected: bool,
    ) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn disabled(
        mut self,
        is_disabled: bool,
    ) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn attached(mut self) -> Self {
        self.is_attached = true;
        self
    }

    pub fn tooltip(
        mut self,
        tip: Tip,
    ) -> Self {
        self.tooltip = Some(tip);
        self
    }

    pub fn on_click(
        mut self,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(act));
        self
    }

    fn corners(
        &self,
        radius: f32,
    ) -> Corners<Pixels> {
        let right = px(radius);
        let left = if self.is_attached { px(0.0) } else { right };
        Corners {
            top_left: left,
            bottom_left: left,
            top_right: right,
            bottom_right: right,
        }
    }
}

impl ParentElement for IconButton {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.children.extend(elements);
    }
}

impl RenderOnce for IconButton {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let shape = self.look.shape();
        let (rest, hover) = self.look.faces(&palette);
        let corners = self.corners(shape.radius);
        let pressable = Pressable {
            id: self.id,
            enabled: !self.is_disabled,
            ring: FocusRing {
                color: palette.tint,
                radius: shape.radius,
                border: shape.border,
            },
            on_click: self.on_click,
        };
        let element = pressable
            .element(window, cx)
            .flex()
            .items_center()
            .justify_center()
            .size(px(shape.side))
            .rounded_tl(corners.top_left)
            .rounded_bl(corners.bottom_left)
            .rounded_tr(corners.top_right)
            .rounded_br(corners.bottom_right)
            .border(px(shape.border))
            .border_color(rest.line)
            .bg(rest.background)
            .text_color(rest.text)
            .when(self.is_selected, |element| element.bg(palette.soft_strong))
            .when(self.is_disabled, |element| element.opacity(OFF_OPACITY))
            .when(!self.is_disabled, |element| {
                element.hover(move |style| style.bg(hover.background).text_color(hover.text))
            })
            .child(Icon::new(self.icon).size(shape.icon))
            .children(self.children);
        let element = worn_by(self.look, self.is_attached, element);
        with_tip(element, self.tooltip)
    }
}

fn worn_by(
    look: IconButtonLook,
    is_attached: bool,
    element: Stateful<Div>,
) -> Stateful<Div> {
    match look {
        IconButtonLook::Corner => element.shadow(elevation::corner_action()),
        IconButtonLook::Banner(BannerRole::Stop, _) if is_attached => element.border_l_0(),
        IconButtonLook::Banner(..) if is_attached => element.child(seam()),
        _ => element,
    }
}

fn seam() -> Div {
    div()
        .absolute()
        .left_0()
        .top_0()
        .bottom_0()
        .w(SEAM)
        .bg(gpui::black().opacity(SEAM_OPACITY))
}

fn with_tip(
    element: Stateful<Div>,
    tip: Option<Tip>,
) -> Stateful<Div> {
    let Some(tip) = tip else {
        return element;
    };
    element.child(tip.probe()).tooltip(tip.builder())
}
