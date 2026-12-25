use gpui::prelude::*;
use gpui::{div, px, Context, TestAppContext, Window};
use quiver_ui::{Dialog, DialogHeader, DialogTitle, Tag};

use crate::open;

const DIALOG: f32 = 520.0;
const LONG: &str =
    "a-very-long-repository-name-for-one-arrow-that-nobody-has-ever-written-with-a-space-in-it";

struct TitledDialog;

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
            .child(DialogTitle::new(LONG))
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
    let (_, cx) = open(cx, |_, _| TitledDialog);
    let dialog = cx.debug_bounds("dialog").expect("the dialog");
    let close = cx.debug_bounds("dialog-close").expect("the close button");
    let count = cx.debug_bounds("count").expect("the count");
    assert_eq!(dialog.size.width, px(DIALOG));
    assert!(count.right() <= close.left(), "{count:?} {close:?}");
}
