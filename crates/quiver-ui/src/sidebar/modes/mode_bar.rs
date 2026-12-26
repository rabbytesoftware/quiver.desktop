use std::rc::Rc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, relative, App, Div, ElementId, FontWeight, Hsla, Stateful, Window};
use quiver_theme::{Radius, Tokens};

use crate::inspect::{probe, Kind};
use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::glide::glided;
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::pictures::icon::Icon;
use crate::sidebar::modes::mode_tab::ModeTab;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::style::focus_ring::FocusRing;
use crate::style::ids::child_id;
use crate::style::palette::Palette;
use crate::style::pressable::Pressable;
use crate::style::quiver_theme::QuiverTheme;
use crate::surfaces::edge::Edge;
use crate::text::cut_text::CutText;

const HEIGHT: f32 = 34.0;
const INSET: f32 = 2.0;
const TAB_HEIGHT: f32 = HEIGHT - 2.0 * INSET;
const TEXT: f32 = 13.0;
const LABEL_GAP: f32 = 5.0;
const ONE_LABEL_FROM: f32 = 280.0;
const EVERY_LABEL_FROM: f32 = 420.0;
const SMALL_ICON: f32 = 14.0;
const LARGE_ICON: f32 = 16.0;
const BAR_INSET: f32 = 8.0;
const BAR_HEIGHT: f32 = 2.0;
const BAR_WASH: f32 = 0.14;
const SLIDE: Pace = Pace {
    span: Duration::from_millis(200),
    curve: Easing::Bezier(CubicBezier::DEFAULT),
};

type PickFn = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ModeBar {
    id: ElementId,
    width: f32,
    tabs: Vec<ModeTab>,
    selected: Option<usize>,
    is_still: bool,
    on_pick: PickFn,
}

impl ModeBar {
    pub fn new(
        id: impl Into<ElementId>,
        width: f32,
        tabs: Vec<ModeTab>,
        on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            width,
            tabs,
            selected: None,
            is_still: false,
            on_pick: Rc::new(on_pick),
        }
    }

    pub fn selected(
        mut self,
        index: Option<usize>,
    ) -> Self {
        self.selected = index;
        self
    }

    pub fn still(
        mut self,
        is_still: bool,
    ) -> Self {
        self.is_still = is_still;
        self
    }

    fn pitch(&self) -> f32 {
        (self.width - INSET) / self.tabs.len() as f32
    }

    fn pill(
        &self,
        index: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let id = child_id(&self.id, "pill");
        let place = glided(id, index as f32, SLIDE, window, cx);
        let quiver = cx.quiver();
        div()
            .debug_selector(|| "mode-pill".into())
            .absolute()
            .top(px(INSET))
            .left(px(INSET + place * self.pitch()))
            .w(px(self.pitch() - INSET))
            .h(px(TAB_HEIGHT))
            .rounded(px(Radius::ROW))
            .bg(quiver.palette.on_glass(quiver.palette.sidebar_tab))
            .when(!quiver.is_dark(), |pill| {
                pill.shadow(elevation::pill()).child(Edge::hairline(
                    quiver.palette.on_glass(quiver.palette.sidebar_line),
                    Radius::ROW,
                ))
            })
    }
}

impl RenderOnce for ModeBar {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let quiver: QuiverTheme = *cx.quiver();
        let palette = quiver.palette;
        let pill = self.selected.map(|index| self.pill(index, window, cx));
        let (selected, width) = (self.selected, self.width);
        let resting = palette.on_glass(palette.sidebar_foreground.opacity(Tokens::RESTING_TAB_INK));
        let tabs: Vec<_> = self
            .tabs
            .into_iter()
            .enumerate()
            .map(|(index, tab)| {
                let pick = self.on_pick.clone();
                let is_selected = selected == Some(index);
                let id: ElementId = tab.probe.clone().into();
                let over = PointerGlide::over(&id, Pace::CONTROL_HOVER, window, cx);
                let base = Pressable {
                    id,
                    enabled: !self.is_still,
                    ring: FocusRing::around(palette.tint, Radius::ROW, 0.0),
                    on_click: Some(Rc::new(move |_, window, cx| pick(index, window, cx))),
                };
                let ink = match (is_selected, self.is_still) {
                    (true, _) => palette.sidebar_tab_foreground,
                    (false, true) => resting,
                    (false, false) => over.color(resting, palette.sidebar_muted_foreground),
                };
                let face = tab_face(base.element(window, cx), tab, is_selected, width, &palette);
                face.text_color(ink).child(over.watcher())
            })
            .collect();
        div()
            .relative()
            .flex()
            .gap(px(INSET))
            .w(px(width))
            .h(px(HEIGHT))
            .p(px(INSET))
            .rounded(px(Radius::FIELD))
            .bg(palette.on_glass(palette.sidebar_foreground.opacity(Tokens::BAR_WASH)))
            .children(pill)
            .children(tabs)
    }
}

fn tab_face(
    base: Stateful<Div>,
    tab: ModeTab,
    is_selected: bool,
    width: f32,
    palette: &Palette,
) -> Stateful<Div> {
    let is_labelled = is_labelled(is_selected, width);
    let icon = match is_selected {
        true => tab.selected_icon,
        false => tab.icon,
    };
    let size = match is_labelled {
        true => LARGE_ICON,
        false => SMALL_ICON,
    };
    let state = match is_selected {
        true => "selected",
        false => "",
    };
    let wash = palette.sidebar_foreground.opacity(BAR_WASH);
    let is_on_a_solid_tab = is_selected && palette.sidebar_tab.is_opaque();
    let track = match is_on_a_solid_tab {
        true => wash,
        false => palette.on_glass(wash),
    };
    base.flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .justify_center()
        .gap(px(LABEL_GAP))
        .h(px(TAB_HEIGHT))
        .rounded(px(Radius::ROW))
        .text_size(px(TEXT))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .child(Icon::new(icon).size(size))
        .when(is_labelled, |face| {
            face.child(CutText::new(tab.label.clone()))
        })
        .children(
            tab.progress
                .map(|fraction| bar(fraction, track, palette.tint)),
        )
        .child(probe(tab.probe, Kind::Tab, tab.label, true, state))
}

fn is_labelled(
    is_selected: bool,
    width: f32,
) -> bool {
    width >= EVERY_LABEL_FROM || is_selected && width >= ONE_LABEL_FROM
}

fn bar(
    fraction: f32,
    track: Hsla,
    done: Hsla,
) -> Div {
    div()
        .absolute()
        .left(px(BAR_INSET))
        .right(px(BAR_INSET))
        .bottom(px(INSET))
        .h(px(BAR_HEIGHT))
        .overflow_hidden()
        .rounded_full()
        .bg(track)
        .child(div().h_full().w(relative(fraction)).bg(done))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_appear_as_the_bar_widens() {
        let labelled = |width| [is_labelled(true, width), is_labelled(false, width)];
        assert_eq!(labelled(278.0), [false, false]);
        assert_eq!(labelled(280.0), [true, false]);
        assert_eq!(labelled(420.0), [true, true]);
    }
}
