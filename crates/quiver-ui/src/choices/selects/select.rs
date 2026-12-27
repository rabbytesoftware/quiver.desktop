use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, transparent_black, App, Div, ElementId, Hsla, KeyDownEvent, SharedString, Stateful,
    Window,
};
use quiver_theme::Radius;

use crate::buttons::face::Face;
use crate::choices::selects::select_look::SelectLook;
use crate::choices::selects::select_option::SelectOption;
use crate::choices::selects::select_shape::SelectShape;
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::palette::{behind, Palette};
use crate::style::pressable::{ClickFn, Pressable, DISABLED_OPACITY};
use crate::surfaces::menus::installed_menu::open_menu;
use crate::surfaces::menus::menu_line::MenuLine;
use crate::surfaces::menus::menu_place::MenuPlace;
use crate::surfaces::menus::opener_bounds::OpenerBounds;
use crate::text::cut_text::CutText;

const CARET: f32 = 12.0;
const BORDER: f32 = 1.0;
const ART_WASH: f32 = 0.22;
const ART_LINE: f32 = 0.38;

type ChangeFn = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type OpenFn = Rc<dyn Fn(MenuPlace, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    options: Vec<SelectOption>,
    value: Option<SharedString>,
    placeholder: SharedString,
    look: SelectLook,
    is_disabled: bool,
    is_invalid: bool,
    on_change: Option<ChangeFn>,
}

impl Select {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
            value: None,
            placeholder: SharedString::default(),
            look: SelectLook::default(),
            is_disabled: false,
            is_invalid: false,
            on_change: None,
        }
    }

    pub fn options(
        mut self,
        options: Vec<SelectOption>,
    ) -> Self {
        self.options = options;
        self
    }

    pub fn value(
        mut self,
        value: Option<SharedString>,
    ) -> Self {
        self.value = value;
        self
    }

    pub fn placeholder(
        mut self,
        text: impl Into<SharedString>,
    ) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn look(
        mut self,
        look: SelectLook,
    ) -> Self {
        self.look = look;
        self
    }

    pub fn disabled(
        mut self,
        is_disabled: bool,
    ) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn invalid(
        mut self,
        is_invalid: bool,
    ) -> Self {
        self.is_invalid = is_invalid;
        self
    }

    pub fn on_change(
        mut self,
        act: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(act));
        self
    }

    fn shown(&self) -> SharedString {
        self.options
            .iter()
            .find(|option| Some(&option.value) == self.value.as_ref())
            .map_or(self.placeholder.clone(), |option| option.label.clone())
    }

    fn lines(&self) -> Vec<MenuLine> {
        let is_chosen = |option: &SelectOption| Some(&option.value) == self.value.as_ref();
        self.options
            .iter()
            .map(|option| MenuLine::choice(option.label.clone(), is_chosen(option)))
            .collect()
    }

    fn opener(&self) -> OpenFn {
        let (lines, options) = (self.lines(), self.options.clone());
        let change = self.on_change.clone();
        Rc::new(move |place, window, cx| {
            let pick = picking(options.clone(), change.clone());
            open_menu(place, lines.clone(), pick, window, cx);
        })
    }

    fn face(
        &self,
        palette: &Palette,
    ) -> Face {
        let plain = Face {
            background: transparent_black(),
            text: palette.foreground,
            line: palette.line,
        };
        match self.look {
            SelectLook::Art(ink) => Face {
                background: behind(ink).opacity(ART_WASH),
                text: ink,
                line: ink.opacity(ART_LINE),
            },
            _ if self.is_invalid => Face {
                line: palette.destructive,
                ..plain
            },
            _ => plain,
        }
    }

    fn hovered(
        &self,
        palette: &Palette,
    ) -> Hsla {
        match self.look {
            SelectLook::Art(ink) => behind(ink).opacity(ART_WASH),
            _ => palette.soft,
        }
    }
}

impl RenderOnce for Select {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let shape = self.look.shape();
        let (label, face, open) = (self.shown(), self.face(&palette), self.opener());
        let hovered = self.hovered(&palette);
        let (caret, bounds) = (caret(shape.caret), OpenerBounds::default());
        let over = (!self.is_disabled)
            .then(|| PointerGlide::over(&self.id, Pace::CONTROL_HOVER, window, cx));
        let pressable = Pressable {
            id: self.id,
            enabled: !self.is_disabled,
            ring: FocusRing::over_the_border(face.text, Radius::CONTROL, BORDER),
            on_click: Some(opening(open.clone(), bounds.clone())),
        };
        let trigger = dressed(pressable.element(window, cx), shape)
            .bg(face.background)
            .border_color(face.line)
            .text_color(face.text)
            .child(div().flex_1().min_w_0().child(CutText::new(label)))
            .child(caret)
            .child(on_the_border().child(bounds.follow()));
        let Some(over) = over else {
            return trigger.opacity(DISABLED_OPACITY);
        };
        trigger
            .bg(over.color(face.background, hovered))
            .child(over.watcher())
            .on_key_down(move |event, window, cx| {
                if !opens(event) {
                    return;
                }
                cx.stop_propagation();
                open(bounds.place(), window, cx);
            })
    }
}

fn picking(
    options: Vec<SelectOption>,
    change: Option<ChangeFn>,
) -> impl FnOnce(usize, &mut Window, &mut App) {
    move |index, window, cx| {
        let Some((option, change)) = options.get(index).zip(change) else {
            return;
        };
        change(option.value.clone(), window, cx);
    }
}

fn opening(
    open: OpenFn,
    bounds: OpenerBounds,
) -> ClickFn {
    Rc::new(move |_, window, cx| open(bounds.place(), window, cx))
}

fn on_the_border() -> Div {
    let outside = px(-BORDER);
    div()
        .absolute()
        .top(outside)
        .left(outside)
        .right(outside)
        .bottom(outside)
}

fn dressed(
    trigger: Stateful<Div>,
    shape: SelectShape,
) -> Stateful<Div> {
    trigger
        .flex()
        .items_center()
        .h(px(shape.height))
        .min_w(px(shape.min_width))
        .map(|trigger| match shape.max_width {
            Some(most) => trigger.max_w(px(most)),
            None => trigger.max_w_full(),
        })
        .pl(px(shape.left - BORDER))
        .pr(px(shape.right - BORDER))
        .rounded(px(Radius::CONTROL))
        .border(px(BORDER))
        .text_size(px(shape.text))
        .font_weight(shape.weight)
        .font_family(shape.family.family())
}

fn caret(right: f32) -> Div {
    div()
        .absolute()
        .right(px(right - BORDER))
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .child(Icon::new(IconName::CaretDown).size(CARET))
}

fn opens(event: &KeyDownEvent) -> bool {
    matches!(event.keystroke.key.as_str(), "up" | "down")
}
