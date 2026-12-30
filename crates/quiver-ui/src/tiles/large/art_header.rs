use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, AnyElement, App, ClickEvent, Corners, Div, ElementId, FontWeight, Hsla, SharedString,
    Window,
};
use quiver_theme::art::Surface;
use quiver_theme::{FontFamily, Radius};

use crate::buttons::icon_button::IconButton;
use crate::buttons::icon_button_look::IconButtonLook;
use crate::inspect::{probe, Kind};
use crate::pictures::icon_name::IconName;
use crate::style::pressable::ClickFn;
use crate::text::hosted::hosted_text::HostedText;
use crate::text::tracked_text::TrackedText;
use crate::text::wrapped_text::wrapping_box;
use crate::tiles::large::ground::ground;
use crate::tiles::large::large_art::{self, LargeArt};
use crate::tiles::large::large_card::{naming, LargeCard};
use crate::tiles::large::large_card_fit::LargeCardFit;
use crate::tiles::tile_art::TileArt;

const TITLE_TRACKING: f32 = -0.045;
const CLOSE_INSET: f32 = 12.0;

#[derive(IntoElement)]
pub struct ArtHeader {
    art_width: f32,
    art: TileArt,
    surface: Option<Surface>,
    source: HostedText,
    close: Option<(ElementId, SharedString, ClickFn)>,
    controls: Vec<AnyElement>,
}

impl ArtHeader {
    pub fn new(
        art_width: f32,
        art: TileArt,
        surface: Option<Surface>,
    ) -> Self {
        Self {
            art_width,
            art,
            surface,
            source: HostedText::default(),
            close: None,
            controls: Vec::new(),
        }
    }

    pub fn source(
        mut self,
        source: impl Into<HostedText>,
    ) -> Self {
        self.source = source.into();
        self
    }

    pub fn on_close(
        mut self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.close = Some((id.into(), label.into(), Rc::new(act)));
        self
    }

    fn title(
        &self,
        size: f32,
        ink: Hsla,
    ) -> TrackedText {
        let name = self.art.name.clone();
        TrackedText::new(name, size, size, TITLE_TRACKING * size, ink)
            .weight(FontWeight::SEMIBOLD)
            .family(FontFamily::Display.family())
            .max_lines(1)
    }
}

impl ParentElement for ArtHeader {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.controls.extend(elements);
    }
}

fn cross(
    (id, label, act): (ElementId, SharedString, ClickFn),
    ink: Hsla,
) -> Div {
    let place = id.to_string();
    let button = IconButton::new(id, IconName::X)
        .look(IconButtonLook::Art(ink))
        .on_click(move |event, window, cx| act(event, window, cx))
        .child(probe(place, Kind::Button, label, true, ""));
    div()
        .absolute()
        .top(px(CLOSE_INSET))
        .right(px(CLOSE_INSET))
        .child(button)
}

impl RenderOnce for ArtHeader {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let fit = LargeCardFit::header(self.art_width);
        let ink = LargeCard::ink(&self.art, self.surface, cx);
        let is_drawn = self.art.is_drawn(cx);
        if self.surface.is_none() {
            self.art.look_at_icon(cx);
        }
        let surface = large_art::surface(&self.art, self.surface, cx);
        let ground = ground(&surface, is_drawn, fit, Radius::CONTROL);
        let on_the_picture = self.art.ink_on_the_picture(cx);
        let title = self.title(fit.title, ink);
        let gap = px(fit.gap);
        let art = LargeArt {
            art: self.art,
            corners: Corners {
                top_right: px(Radius::CONTROL),
                ..Corners::default()
            },
        };
        let words = div()
            .flex()
            .flex_col()
            .items_start()
            .flex_1()
            .min_w_0()
            .px(px(fit.padding_x))
            .py(px(fit.padding_y))
            .child(
                wrapping_box()
                    .debug_selector(|| "art-header.source".into())
                    .w_full()
                    .mb_auto()
                    .child(naming(self.source, ink)),
            )
            .child(
                wrapping_box()
                    .debug_selector(|| "art-header.name".into())
                    .w_full()
                    .mt(gap)
                    .child(title),
            )
            .children(
                self.controls
                    .into_iter()
                    .map(|control| div().mt(gap).child(control)),
            )
            .child(div().mt_auto().pt(gap));
        let picture = div()
            .relative()
            .flex_none()
            .w(px(fit.banner_width))
            .h_full()
            .child(art);
        div()
            .relative()
            .flex()
            .flex_none()
            .w_full()
            .h(px(fit.banner_height()))
            .child(ground)
            .child(words)
            .child(picture)
            .children(self.close.map(|close| cross(close, on_the_picture)))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use gpui::{Context, Modifiers, TestAppContext};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    const ART: f32 = 240.0;
    const WIDTH: f32 = 820.0;

    struct Shown(Rc<Cell<usize>>);

    impl Render for Shown {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let closed = self.0.clone();
            let art = TileArt::new("PostgreSQL", "rabbyte", "P", 255.0);
            let header = ArtHeader::new(ART, art, None)
                .source("github.com/rabbyte/postgres@v17")
                .on_close("cross", "Close", move |_, _, _| {
                    closed.set(closed.get() + 1);
                })
                .child("Linux");
            div().w(px(WIDTH)).child(header)
        }
    }

    #[gpui::test]
    fn the_art_is_whole_at_the_right_and_the_cross_on_it_closes(cx: &mut TestAppContext) {
        let (mode, backing) = (Mode::Light, Backing::Opaque);
        cx.update(|cx| crate::install(cx, mode, backing, &Tokens::neutral(mode, backing)));
        let closed = Rc::new(Cell::new(0));
        let counted = closed.clone();
        let (_, window) = cx.add_window_view(move |_, _| Shown(counted));
        let art = window.debug_bounds("large-art-drawn").unwrap();
        assert_eq!(art.size, gpui::size(px(ART), px(ART / 2.0)));
        assert_eq!(art.right(), px(WIDTH));
        let cross = window.debug_bounds("cross").unwrap();
        assert!(art.contains(&cross.center()));
        window.simulate_click(cross.center(), Modifiers::none());
        assert_eq!(closed.get(), 1);
    }

    struct Inspecting;

    impl Render for Inspecting {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            const ABOVE_THE_CONTROL: f32 = 6.0;
            let art = TileArt::new("Minecraft Server", "rabbyte", "M", 255.0);
            let control = div()
                .debug_selector(|| "control".into())
                .mt(px(ABOVE_THE_CONTROL))
                .h(px(28.0));
            let header = ArtHeader::new(300.0, art, None)
                .source("github.com/rabbyte/minecraft-with-a-long-name@v1.21.4")
                .child(control);
            div().w(px(700.0)).child(header)
        }
    }

    #[gpui::test]
    fn the_name_has_as_much_room_above_it_as_there_is_below_the_control(cx: &mut TestAppContext) {
        let (mode, backing) = (Mode::Light, Backing::Opaque);
        cx.update(|cx| crate::install(cx, mode, backing, &Tokens::neutral(mode, backing)));
        let (_, window) = cx.add_window_view(|_, _| Inspecting);
        let mut row = |part| {
            let bounds = window.debug_bounds(part).unwrap();
            [bounds.origin.y, bounds.size.height].map(f32::from)
        };
        let found = ["art-header.source", "art-header.name", "control"].map(&mut row);
        let wanted = [[14.0, 30.8], [52.4, 36.0], [100.4, 28.0]];
        for (found, wanted) in found.iter().flatten().zip(wanted.iter().flatten()) {
            assert!((found - wanted).abs() <= 0.5, "{found} for {wanted}");
        }
    }
}
