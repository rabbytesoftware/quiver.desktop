use gpui::prelude::*;
use gpui::{div, px, size, Context, TestAppContext, Window};
use quiver_ui::{Dialog, DialogHeader, DialogTitle, Tag};

use crate::open;

const DIALOG: f32 = 520.0;
const TITLE_LINE: f32 = 24.0;
const LONG: &str =
    "a-very-long-repository-name-for-one-arrow-that-nobody-has-ever-written-with-a-space-in-it";

struct TitledDialog(&'static str);

impl Render for TitledDialog {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let count = div()
            .debug_selector(|| "count".into())
            .flex_none()
            .child(Tag::new("12"));
        let row = div()
            .flex()
            .items_center()
            .child(DialogTitle::new(self.0))
            .child(count);
        let header = DialogHeader::new().child(row);
        let dialog = Dialog::new("dialog").open(true).width(DIALOG);
        div().size_full().child(dialog.child(header))
    }
}

#[gpui::test]
fn a_long_word_in_the_title_of_a_dialog_leaves_room_for_what_stands_beside_it(
    cx: &mut TestAppContext
) {
    let (_, cx) = open(cx, |_, _| TitledDialog(LONG));
    let dialog = cx.debug_bounds("dialog").expect("the dialog");
    let close = cx.debug_bounds("dialog-close").expect("the close button");
    let count = cx.debug_bounds("count").expect("the count");
    assert_eq!(dialog.size.width, px(DIALOG));
    assert!(count.right() <= close.left(), "{count:?} {close:?}");
}

#[gpui::test]
fn a_title_is_one_line_however_long_it_is(cx: &mut TestAppContext) {
    for title in [
        "Start Minecraft Server",
        LONG,
        "Start an arrow whose name has many words in it",
    ] {
        let (_, cx) = open(cx, move |_, _| TitledDialog(title));
        for width in [1384.0, 800.0, 420.0] {
            cx.simulate_resize(size(px(width), px(600.0)));
            let shown = cx.debug_bounds("dialog-title").unwrap();
            assert_eq!(shown.size.height, px(TITLE_LINE), "{title} at {width}");
            assert!(shown.size.width > px(TITLE_LINE), "{title} at {width}");
        }
    }
}
