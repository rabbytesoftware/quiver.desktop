use gpui::prelude::*;
use gpui::{div, px, AnyElement, Bounds, Context, Pixels, TestAppContext, Window};
use quiver_ui::{Badge, BarNumbers, DotBar, DropLine, GlyphKind, NoticeRow, ProgressBlock};

use crate::open;

const ROW: f32 = 300.0;

type Build = fn() -> AnyElement;

struct Host {
    build: Build,
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let held = div()
            .debug_selector(|| "held".into())
            .relative()
            .child((self.build)());
        div().flex().items_start().child(held)
    }
}

fn bounds_of<const N: usize>(
    cx: &mut TestAppContext,
    build: Build,
    selectors: [&'static str; N],
) -> [Bounds<Pixels>; N] {
    let (_, cx) = open(cx, move |_, _| Host { build });
    selectors.map(|selector| cx.debug_bounds(selector).expect(selector))
}

#[gpui::test]
fn the_progress_bar_is_as_long_as_what_is_done(cx: &mut TestAppContext) {
    let narrow = || ProgressBlock::new("Installing", "Unpacking", 0.25).into_any_element();
    let wide = || {
        ProgressBlock::new("Installing", "Unpacking", 0.5)
            .over_the_info_button()
            .into_any_element()
    };
    let builds: [(Build, f32, f32); 2] = [(narrow, 180.0, 45.0), (wide, 224.0, 112.0)];
    for (build, width, done) in builds {
        let [block, bar] = bounds_of(cx, build, ["progress-block", "progress-done"]);
        assert_eq!((block.size.width, bar.size.width), (px(width), px(done)));
        assert_eq!(bar.bottom(), block.bottom());
    }
}

fn bar(width: f32) -> AnyElement {
    let numbers = BarNumbers {
        percent: Some("100%".into()),
        stage: "Downloading".into(),
        kept_end: None,
        step: Some("2/4 - Unpacking the files".into()),
        speed: Some("3.4 MB/s".into()),
        time_left: Some("39 s left".into()),
        size: Some("47.2 MB of 176.2 MB".into()),
    };
    DotBar::new("bar", width, numbers).into_any_element()
}

#[gpui::test]
fn the_percentage_is_as_wide_in_a_narrow_bar(cx: &mut TestAppContext) {
    let selectors = ["bar", "dot-bar-percent"];
    let [wide, percent] = bounds_of(cx, || bar(900.0), selectors);
    let [narrow, still] = bounds_of(cx, || bar(200.0), selectors);
    assert_eq!(
        [wide, narrow].map(|bar| bar.size.width),
        [px(900.0), px(200.0)]
    );
    assert_eq!(percent.size, still.size);
    assert!(percent.size.width > px(0.0));
}

#[gpui::test]
fn a_verb_without_a_step_stands_alone_in_the_middle(cx: &mut TestAppContext) {
    let alone = || ProgressBlock::new("Working", "", 0.0).into_any_element();
    let [block, verb] = bounds_of(cx, alone, ["progress-block", "progress-verb"]);
    assert_eq!(verb.center(), block.center());
    let stepped = || ProgressBlock::new("Working", "Unpacking", 0.0).into_any_element();
    let both = ["progress-block", "progress-verb", "progress-step"];
    let [block, verb, step] = bounds_of(cx, stepped, both);
    assert_eq!(
        (verb.left(), step.left()),
        (block.left() + px(16.0), verb.left())
    );
    assert_eq!(verb.bottom(), step.top());
}

fn beside_a_button(room: f32) -> AnyElement {
    let sentence = ProgressBlock::new("Waiting for E2E Desktop to close", "", 0.0)
        .keeping_end(Some(" to close".into()));
    div()
        .flex()
        .w(px(room))
        .child(sentence)
        .child(
            div()
                .debug_selector(|| "button".into())
                .flex_none()
                .size(px(44.0)),
        )
        .into_any_element()
}

#[gpui::test]
fn a_sentence_has_all_the_room_up_to_the_button_and_takes_what_it_needs(cx: &mut TestAppContext) {
    let selectors = ["progress-block", "progress-verb", "button"];
    let [block, verb, button] = bounds_of(cx, || beside_a_button(900.0), selectors);
    assert!(block.size.width > px(180.0));
    assert_eq!(block.size.width, verb.size.width + px(32.0));
    assert_eq!(button.left(), block.right());
    let [block, verb, button] = bounds_of(cx, || beside_a_button(240.0), selectors);
    assert_eq!((block.size.width, verb.size.width), (px(196.0), px(164.0)));
    assert_eq!(button.left(), block.right());
}

#[gpui::test]
fn the_drop_line_stands_between_rows_and_in_the_tail(cx: &mut TestAppContext) {
    let above = || row(DropLine::above_a_row());
    let below = || row(DropLine::below_a_row());
    let between = || row(DropLine::between_rows());
    let tail = || row(DropLine::after_the_last_row());
    let builds: [(Build, f32, f32); 4] = [
        (above, -4.0, 1.0),
        (below, 36.0, 1.0),
        (between, -1.0, 8.0),
        (tail, 6.0, 8.0),
    ];
    for (build, top, inset) in builds {
        let [held, line] = bounds_of(cx, build, ["held", "drop-line"]);
        assert_eq!(line.top() - held.top(), px(top));
        assert_eq!(line.left() - held.left(), px(inset));
        assert_eq!(held.right() - line.right(), px(inset));
    }
}

fn row(line: DropLine) -> AnyElement {
    div().w(px(ROW)).h(px(36.)).child(line).into_any_element()
}

#[gpui::test]
fn a_notice_keeps_its_action_at_its_end_beside_a_long_text(cx: &mut TestAppContext) {
    let build = || {
        let action = div()
            .debug_selector(|| "action".into())
            .flex_none()
            .size(px(24.));
        let text = "Home Lab does not answer. ".repeat(4);
        div()
            .w(px(ROW))
            .child(NoticeRow::new(text).action(action))
            .into_any_element()
    };
    let [held, action] = bounds_of(cx, build, ["held", "action"]);
    assert_eq!(held.right() - action.right(), px(14.0));
    assert_eq!(action.size.width, px(24.0));
    assert!(held.size.height > px(36.0), "the text wraps: {held:?}");
}

#[gpui::test]
fn a_badge_makes_room_for_its_glyph(cx: &mut TestAppContext) {
    let plain = || Badge::new("Running").into_any_element();
    let marked = || {
        Badge::new("Running")
            .glyph("glyph", GlyphKind::Running)
            .into_any_element()
    };
    let [without] = bounds_of(cx, plain, ["held"]);
    let [with] = bounds_of(cx, marked, ["held"]);
    assert_eq!(without.size.height, px(22.0));
    assert_eq!(with.size.width - without.size.width, px(22.0));
}
