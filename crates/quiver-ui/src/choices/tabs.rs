use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, transparent_black, App, Div, ElementId, FocusHandle, FontWeight, KeyDownEvent,
    SharedString, Stateful, Window,
};
use quiver_theme::FontFamily;

use crate::choices::tab_item::TabItem;
use crate::choices::tabs_look::TabsLook;
use crate::inspect::{probe, Kind};
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus::keyed_focus;
use crate::style::focus_ring::FocusRing;
use crate::style::ids::child_id;
use crate::style::palette::Palette;
use crate::style::pressable::{ClickFn, Pressable};
use crate::text::words::words;

const GAP: f32 = 18.0;
const TEXT: f32 = 13.0;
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
    look: TabsLook,
    on_change: Option<ChangeFn>,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tabs: Vec::new(),
            selected: 0,
            look: TabsLook::default(),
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

    pub fn look(
        mut self,
        look: TabsLook,
    ) -> Self {
        self.look = look;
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
        let tabs = self.tabs.iter().enumerate();
        let ids: Vec<ElementId> = tabs
            .map(|(index, tab)| match tab.id.clone() {
                Some(id) => id.into(),
                None => child_id(&self.id, index.to_string()),
            })
            .collect();
        let handles: Rc<[FocusHandle]> = ids.iter().map(|id| keyed_focus(id, window, cx)).collect();
        let padding = self.look.padding();
        let mut row = div().flex().gap(px(GAP)).text_size(px(TEXT));
        for (index, (tab, id)) in self.tabs.into_iter().zip(ids).enumerate() {
            let pressable = Pressable {
                id,
                enabled: true,
                ring: FocusRing::around(palette.tint, 0.0, 0.0),
                on_click: self.on_change.clone().map(|act| picking(act, index)),
            };
            let element = pressable
                .element(window, cx)
                .on_key_down(walking(handles.clone(), index));
            row = row.child(face(
                element.py(px(padding)),
                tab,
                index == self.selected,
                &palette,
            ));
        }
        row
    }
}

fn picking(
    change: ChangeFn,
    index: usize,
) -> ClickFn {
    Rc::new(move |_, window, cx| change(index, window, cx))
}

fn walking(
    handles: Rc<[FocusHandle]>,
    from: usize,
) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) {
    move |event, window, cx| {
        let Some(next) = moved_to(event, from, handles.len()) else {
            return;
        };
        window.focus(&handles[next]);
        cx.stop_propagation();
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
            .child(words(count.to_string()))
    });
    element
        .flex()
        .items_baseline()
        .border_b(px(LINE))
        .border_color(transparent_black())
        .text_color(palette.muted_foreground)
        .when(is_selected, |element| {
            element
                .border_color(palette.foreground)
                .text_color(palette.foreground)
                .font_weight(FontWeight::SEMIBOLD)
        })
        .child(words(tab.label.clone()))
        .children(count)
        .children(tab.id.map(|id| reported(id, tab.label, is_selected)))
}

fn reported(
    id: SharedString,
    label: SharedString,
    is_selected: bool,
) -> impl IntoElement {
    let state = match is_selected {
        true => "selected",
        false => "",
    };
    probe(id, Kind::Tab, label, true, state)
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
