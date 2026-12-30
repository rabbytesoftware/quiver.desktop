use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    black, div, point, px, Bounds, Context, FontStyle, FontWeight, Modifiers, MouseButton, Pixels,
    Point, TestAppContext, VisualTestContext, Window,
};
use quiver_ui::{FlowingLook, FlowingPiece, FlowingText};

use crate::open;

const LINE: f32 = 22.0;
const ADDRESS: &str = "https://quiver.dev/docs";

struct Page {
    pieces: Rc<[FlowingPiece]>,
    width: f32,
}

impl Render for Page {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let look = FlowingLook {
            size: px(14.0),
            line_height: px(LINE),
            ink: black(),
            code_family: "JetBrains Mono".into(),
            code_size: px(12.0),
            code_ground: black(),
        };
        let text = FlowingText::new("text", self.pieces.clone(), look);
        let end = div().debug_selector(|| "end".into()).h(px(1.0));
        div()
            .p(px(40.0))
            .child(div().w(px(self.width)).child(text).child(end))
    }
}

fn plain(text: &str) -> FlowingPiece {
    FlowingPiece {
        text: text.to_owned().into(),
        weight: FontWeight::NORMAL,
        style: FontStyle::Normal,
        is_code: false,
        link: None,
    }
}

fn code(text: &str) -> FlowingPiece {
    FlowingPiece {
        is_code: true,
        ..plain(text)
    }
}

fn link(text: &str) -> FlowingPiece {
    FlowingPiece {
        link: Some(ADDRESS.into()),
        ..plain(text)
    }
}

fn page<'a>(
    pieces: &[FlowingPiece],
    width: f32,
    cx: &'a mut TestAppContext,
) -> (Bounds<Pixels>, &'a mut VisualTestContext) {
    let pieces: Rc<[FlowingPiece]> = pieces.into();
    let (_, cx) = open(cx, move |_, _| Page { pieces, width });
    let bounds = cx.debug_bounds("text").unwrap();
    (bounds, cx)
}

fn drag(
    from: Point<Pixels>,
    to: Point<Pixels>,
    cx: &mut VisualTestContext,
) {
    let none = Modifiers::none();
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    cx.simulate_mouse_move(to, MouseButton::Left, none);
    cx.simulate_mouse_up(to, MouseButton::Left, none);
}

fn copied(cx: &mut VisualTestContext) -> Option<String> {
    let copy = match cfg!(target_os = "macos") {
        true => "cmd-c",
        false => "ctrl-c",
    };
    cx.simulate_keystrokes(copy);
    cx.read_from_clipboard()?.text()
}

#[gpui::test]
fn a_text_with_code_is_as_high_as_its_rows_and_never_cut(cx: &mut TestAppContext) {
    let pieces = [
        plain("Set "),
        code("MOTD"),
        plain(" and "),
        code("MAX_PLAYERS_OF_THE_SERVER_AT_ONCE"),
        plain(", then start it."),
    ];
    let mut before = 0.0;
    for (width, least) in [(900.0, 1.0), (240.0, 2.0), (90.0, 5.0)] {
        let (bounds, window) = page(&pieces, width, cx);
        let rows = f32::from(bounds.size.height) / LINE;
        assert_eq!(rows.fract(), 0.0, "{width}");
        assert!(rows >= least && rows > before, "{width}: {rows}");
        assert_eq!(bounds.size.width, px(width));
        let end = window.debug_bounds("end").unwrap();
        assert_eq!(end.top(), bounds.bottom());
        before = rows;
    }
}

#[gpui::test]
fn what_is_marked_across_its_pieces_and_rows_is_copied(cx: &mut TestAppContext) {
    let pieces = [plain("Set "), code("MOTD"), plain(" first")];
    for width in [600.0, 70.0] {
        let (bounds, window) = page(&pieces, width, cx);
        let start = bounds.origin + point(px(0.0), px(LINE / 2.0));
        let end = bounds.bottom_right() - point(px(1.0), px(LINE / 2.0));
        drag(start, end, window);
        assert_eq!(copied(window).as_deref(), Some("Set MOTD first"), "{width}");
    }
}

#[gpui::test]
fn a_press_elsewhere_lets_go_of_what_was_marked(cx: &mut TestAppContext) {
    let (bounds, window) = page(&[plain("Set "), code("MOTD")], 600.0, cx);
    let start = bounds.origin + point(px(0.0), px(LINE / 2.0));
    drag(
        start,
        bounds.bottom_right() - point(px(1.0), px(1.0)),
        window,
    );
    window.simulate_click(point(px(5.0), px(5.0)), Modifiers::none());
    window.simulate_click(start, Modifiers::none());
    assert_eq!(copied(window), None);
}

#[gpui::test]
fn a_link_opens_on_a_click_and_not_after_a_drag(cx: &mut TestAppContext) {
    let (bounds, window) = page(&[link("the guide"), code("x")], 600.0, cx);
    let start = bounds.origin + point(px(4.0), px(LINE / 2.0));
    drag(start, start + point(px(30.0), px(0.0)), window);
    assert_eq!(window.opened_url(), None);
    window.simulate_click(point(px(5.0), px(5.0)), Modifiers::none());
    window.simulate_click(start, Modifiers::none());
    assert_eq!(window.opened_url().as_deref(), Some(ADDRESS));
}

#[gpui::test]
fn a_link_opens_although_the_hand_shook(cx: &mut TestAppContext) {
    for (way, opens) in [(14.0, false), (3.0, true)] {
        for from in 4..24 {
            let address = format!("{ADDRESS}/{from}");
            let shown = FlowingPiece {
                link: Some(address.clone().into()),
                ..plain("the guide of it")
            };
            let (bounds, window) = page(&[shown], 600.0, cx);
            let start = bounds.origin + point(px(from as f32), px(LINE / 2.0));
            drag(start, start + point(px(way), px(0.0)), window);
            let opened = window.opened_url();
            assert_eq!(opened, opens.then_some(address), "{from} {way}");
        }
    }
}

#[gpui::test]
fn only_a_held_button_marks(cx: &mut TestAppContext) {
    let (bounds, window) = page(&[plain("Set "), code("MOTD")], 600.0, cx);
    let start = bounds.origin + point(px(0.0), px(LINE / 2.0));
    let end = start + point(px(40.0), px(0.0));
    window.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_move(end, None, Modifiers::none());
    assert_eq!(copied(window), None);
    window.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    assert!(copied(window).is_some());
}
