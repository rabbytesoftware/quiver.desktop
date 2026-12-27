use std::rc::Rc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    div, px, AnyElement, App, ClickEvent, Corners, Div, Edges, ElementId, FocusHandle, Pixels,
    Window,
};

use crate::buttons::banner_role::BannerRole;
use crate::buttons::face::Face;
use crate::buttons::icon_button_look::IconButtonLook;
use crate::buttons::plate::Plate;
use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::glide::glided;
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::sidebar::hosts::host_icon::HostIcon;
use crate::sidebar::hosts::host_status::HostStatus;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::style::focus::keyed_focus;
use crate::style::focus_ring::FocusRing;
use crate::style::ids::child_id;
use crate::style::pressable::{ClickFn, Pressable};
use crate::surfaces::tooltips::tip::Tip;
use crate::surfaces::tooltips::tip_ext::TipExt;

const OFF_OPACITY: f32 = 0.3;
const MIRROR: Pace = Pace {
    span: Duration::from_millis(200),
    curve: Easing::Bezier(CubicBezier::DEFAULT),
};
const SEAM: Pixels = px(1.0);
const SEAM_OPACITY: f32 = 0.14;

#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: IconName,
    status: Option<HostStatus>,
    is_mirrored: bool,
    look: IconButtonLook,
    height: Option<f32>,
    is_selected: bool,
    is_disabled: bool,
    is_still: bool,
    is_attached: bool,
    on_click: Option<ClickFn>,
    tooltip: Option<Tip>,
    focus: Option<FocusHandle>,
    children: Vec<AnyElement>,
}

impl IconButton {
    pub(crate) const BANNER_WIDTH: f32 = 44.0;

    pub fn new(
        id: impl Into<ElementId>,
        icon: IconName,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            status: None,
            is_mirrored: false,
            look: IconButtonLook::default(),
            height: None,
            is_selected: false,
            is_disabled: false,
            is_still: false,
            is_attached: false,
            on_click: None,
            tooltip: None,
            focus: None,
            children: Vec::new(),
        }
    }

    pub fn status(
        mut self,
        status: HostStatus,
    ) -> Self {
        self.status = Some(status);
        self
    }

    pub fn mirrored(
        mut self,
        is_mirrored: bool,
    ) -> Self {
        self.is_mirrored = is_mirrored;
        self
    }

    pub fn look(
        mut self,
        look: IconButtonLook,
    ) -> Self {
        self.look = look;
        self
    }

    pub fn height(
        mut self,
        height: f32,
    ) -> Self {
        self.height = Some(height);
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

    pub fn still(
        mut self,
        is_still: bool,
    ) -> Self {
        self.is_still = is_still;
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

    pub fn focus_through(
        mut self,
        focus: &FocusHandle,
    ) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    fn picture(
        &self,
        size: f32,
        mirrored: f32,
    ) -> AnyElement {
        let Some(status) = self.status else {
            let icon = Icon::new(self.icon).size(size);
            return icon.mirrored(mirrored).into_any_element();
        };
        HostIcon::new(self.icon, status).into_any_element()
    }

    fn attached_role(&self) -> Option<BannerRole> {
        match self.look {
            IconButtonLook::Banner(role, _) if self.is_attached => Some(role),
            _ => None,
        }
    }

    fn corners(
        &self,
        radius: f32,
    ) -> Corners<Pixels> {
        let right = px(radius);
        if !self.is_attached {
            return Corners::all(right);
        }
        Corners {
            top_right: right,
            bottom_right: right,
            ..Corners::all(px(0.0))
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
        let (shape, corners) = (self.look.shape(), self.corners(self.look.shape().radius));
        let attached = self.attached_role();
        let (rest, hover) = self.look.faces(&palette);
        let side = f32::from(u8::from(self.is_mirrored));
        let mirrored = glided(child_id(&self.id, "mirror"), side, MIRROR, window, cx);
        let picture = self.picture(shape.icon, mirrored);
        let background = match self.is_selected {
            true => self.look.selected(&palette),
            false => rest.background,
        };
        let is_enabled = !self.is_disabled && !self.is_still;
        let over =
            is_enabled.then(|| PointerGlide::over(&self.id, Pace::CONTROL_HOVER, window, cx));
        let rest = Face { background, ..rest };
        let face = match &over {
            Some(over) => rest.under(hover, over),
            None => rest,
        };
        let own_focus = || keyed_focus(&self.id, window, cx);
        let focus = self.focus.clone().unwrap_or_else(own_focus);
        let pressable = Pressable {
            id: self.id,
            enabled: is_enabled,
            ring: FocusRing::around(self.look.ring(&palette), shape.radius, shape.border),
            on_click: self.on_click,
        };
        let (element, ring) = pressable.apart_through(&focus, window, cx);
        let plate = Plate {
            face,
            corners,
            border: borders(px(shape.border), attached),
            children: ring
                .into_iter()
                .chain(seam(attached))
                .map(Div::into_any_element)
                .collect(),
        };
        let element = element
            .flex()
            .items_center()
            .justify_center()
            .w(px(shape.side))
            .h(px(self.height.unwrap_or(shape.side)))
            .text_color(face.text)
            .when(self.is_disabled, |element| element.opacity(OFF_OPACITY));
        let element = match self.look {
            IconButtonLook::Banner(..) => plate.under(element),
            IconButtonLook::Corner => plate.on(element).shadow(elevation::corner_action()),
            IconButtonLook::Header
            | IconButtonLook::Sidebar
            | IconButtonLook::Dialog
            | IconButtonLook::Art(_)
            | IconButtonLook::Small => plate.on(element),
        };
        element
            .child(picture)
            .children(over.map(|over| over.watcher()))
            .children(self.children)
            .when_some(self.tooltip.filter(|_| !self.is_still), |element, tip| {
                element.tip(tip)
            })
    }
}

fn borders(
    width: Pixels,
    attached: Option<BannerRole>,
) -> Edges<Pixels> {
    let all = Edges::all(width);
    match attached {
        Some(BannerRole::Stop) => Edges {
            left: px(0.0),
            ..all
        },
        _ => all,
    }
}

fn seam(attached: Option<BannerRole>) -> Option<Div> {
    let role = attached?;
    let seam = div()
        .absolute()
        .left_0()
        .top_0()
        .bottom_0()
        .w(SEAM)
        .bg(gpui::black().opacity(SEAM_OPACITY));
    (role != BannerRole::Stop).then_some(seam)
}
