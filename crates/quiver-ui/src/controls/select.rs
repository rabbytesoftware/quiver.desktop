use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, ElementId, KeyDownEvent, SharedString, Window};
use quiver_theme::Radius;

use crate::controls::select_look::SelectLook;
use crate::controls::select_option::SelectOption;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::pressable::{FocusRing, Pressable, DISABLED_OPACITY};
use crate::style::theme::ActiveQuiver;
use crate::surfaces::menu_line::MenuLine;
use crate::surfaces::system_menu::open_menu;

const CARET: f32 = 12.0;
const BORDER: f32 = 1.0;

type ChangeFn = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type OpenFn = Rc<dyn Fn(&mut Window, &mut App)>;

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

    fn opener(&self) -> OpenFn {
        let (options, current) = (self.options.clone(), self.value.clone());
        let change = self.on_change.clone();
        Rc::new(move |window, cx| {
            let lines = options
                .iter()
                .map(|option| {
                    MenuLine::choice(
                        option.label.clone(),
                        Some(&option.value) == current.as_ref(),
                    )
                })
                .collect();
            let (options, change) = (options.clone(), change.clone());
            let pick = move |index: usize, window: &mut Window, cx: &mut App| {
                let Some((option, change)) = options.get(index).zip(change) else {
                    return;
                };
                change(option.value.clone(), window, cx);
            };
            open_menu(lines, pick, window, cx);
        })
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
        let (label, open) = (self.shown(), self.opener());
        let open_by_key = open.clone();
        let line = if self.is_invalid {
            palette.destructive
        } else {
            palette.line
        };
        let hover = palette.soft;
        let is_enabled = !self.is_disabled;
        let pressable = Pressable {
            id: self.id,
            enabled: is_enabled,
            ring: FocusRing {
                color: palette.tint,
                radius: Radius::CONTROL,
                border: BORDER,
            },
            on_click: Some(Rc::new(move |_, window, cx| open(window, cx))),
        };
        pressable
            .element(window, cx)
            .flex()
            .items_center()
            .h(px(shape.height))
            .min_w(px(shape.min_width))
            .max_w_full()
            .pl(px(shape.left - BORDER))
            .pr(px(shape.right - BORDER))
            .rounded(px(Radius::CONTROL))
            .border_1()
            .border_color(line)
            .text_size(px(shape.text))
            .font_weight(shape.weight)
            .font_family(shape.family.family())
            .text_color(palette.foreground)
            .when(is_enabled, |trigger| {
                trigger
                    .hover(move |style| style.bg(hover))
                    .on_key_down(move |event, window, cx| {
                        if !opens(event) {
                            return;
                        }
                        cx.stop_propagation();
                        open_by_key(window, cx);
                    })
            })
            .when(self.is_disabled, |trigger| {
                trigger.opacity(DISABLED_OPACITY)
            })
            .child(div().flex_1().min_w_0().truncate().child(label))
            .child(
                div()
                    .absolute()
                    .right(px(shape.caret - BORDER))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .child(Icon::new(IconName::CaretDown).size(CARET)),
            )
    }
}

fn opens(event: &KeyDownEvent) -> bool {
    matches!(event.keystroke.key.as_str(), "up" | "down")
}
