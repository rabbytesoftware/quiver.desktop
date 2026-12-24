use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, transparent_black, App, Div, ElementId, FocusHandle, FontWeight, KeyDownEvent,
    Stateful, Window,
};
use quiver_theme::FontFamily;

use crate::controls::tab_item::TabItem;
use crate::style::focus::keyed_focus;
use crate::style::ids::child_id;
use crate::style::palette::Palette;
use crate::style::pressable::{FocusRing, Pressable};
use crate::style::theme::ActiveQuiver;

const GAP: f32 = 18.0;
const TEXT: f32 = 13.0;
const PADDING: f32 = 8.0;
const LINE: f32 = 2.0;
const COUNT_TEXT: f32 = 10.0;
const COUNT_GAP: f32 = 3.0;
const COUNT_OPACITY: f32 = 0.7;

type ChangeFn = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    tabs: Vec<TabItem>,
    selected: usize,
    on_change: Option<ChangeFn>,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tabs: Vec::new(),
            selected: 0,
            on_change: None,
        }
    }

    pub fn tab(
        mut self,
        tab: TabItem,
    ) -> Self {
        self.tabs.push(tab);
        self
    }

    pub fn selected(
        mut self,
        index: usize,
    ) -> Self {
        self.selected = index;
        self
    }

    pub fn on_change(
        mut self,
        act: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(act));
        self
    }
}

impl RenderOnce for Tabs {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let ids: Vec<ElementId> = (0..self.tabs.len())
            .map(|index| child_id(&self.id, index.to_string()))
            .collect();
        let handles: Rc<[FocusHandle]> = ids.iter().map(|id| keyed_focus(id, window, cx)).collect();
        let (selected, change) = (self.selected, self.on_change);
        let tabs = self.tabs.into_iter().zip(ids).enumerate();
        let tabs: Vec<_> = tabs
            .map(|(index, (tab, id))| {
                let change = change.clone();
                let pressable = Pressable {
                    id,
                    enabled: true,
                    ring: FocusRing {
                        color: palette.tint,
                        radius: 0.0,
                        border: 0.0,
                    },
                    on_click: change.map(|change| {
                        Rc::new(move |_: &_, window: &mut Window, cx: &mut App| {
                            change(index, window, cx)
                        }) as _
                    }),
                };
                let handles = handles.clone();
                pressable
                    .element(window, cx)
                    .on_key_down(move |event, window, cx| {
                        let Some(next) = moved_to(event, index, handles.len()) else {
                            return;
                        };
                        window.focus(&handles[next]);
                        cx.stop_propagation();
                    })
                    .map(|element| face(element, tab, index == selected, &palette))
            })
            .collect();
        div().flex().gap(px(GAP)).text_size(px(TEXT)).children(tabs)
    }
}

fn face(
    element: Stateful<Div>,
    tab: TabItem,
    is_selected: bool,
    palette: &Palette,
) -> Stateful<Div> {
    let count = tab.count.map(|count| {
        div()
            .ml(px(COUNT_GAP))
            .font_family(FontFamily::Mono.family())
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(COUNT_TEXT))
            .opacity(COUNT_OPACITY)
            .child(count.to_string())
    });
    element
        .flex()
        .items_center()
        .py(px(PADDING))
        .border_b(px(LINE))
        .border_color(transparent_black())
        .text_color(palette.muted_foreground)
        .when(is_selected, |element| {
            element
                .border_color(palette.foreground)
                .text_color(palette.foreground)
                .font_weight(FontWeight::SEMIBOLD)
        })
        .child(tab.label)
        .children(count)
}

fn moved_to(
    event: &KeyDownEvent,
    from: usize,
    count: usize,
) -> Option<usize> {
    match event.keystroke.key.as_str() {
        "right" => Some((from + 1) % count),
        "left" => Some((from + count - 1) % count),
        "home" => Some(0),
        "end" => Some(count - 1),
        _ => None,
    }
}
