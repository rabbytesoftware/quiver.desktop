use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{canvas, div, px, Context, TestAppContext, VisualTestContext, Window};
use quiver_ui::Photo;

use crate::open;

const PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4,
    0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0xfc, 0xcf, 0xc0, 0x50,
    0x0f, 0x00, 0x04, 0x85, 0x01, 0x80, 0x84, 0xa9, 0x8c, 0x21, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45,
    0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

struct Host {
    path: PathBuf,
    stand_in_paints: Rc<Cell<usize>>,
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let paints = self.stand_in_paints.clone();
        let stand_in = canvas(
            |_, _, _| (),
            move |_, (), _, _| paints.set(paints.get() + 1),
        );
        div()
            .relative()
            .size(px(100.))
            .child(Photo::new(self.path.clone()).stand_in(stand_in))
    }
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
    }
    cx.run_until_parked();
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("quiver-photo-test-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("image.png")
}

fn paints_after_loading(
    path: PathBuf,
    cx: &mut TestAppContext,
) -> (usize, usize) {
    let paints = Rc::new(Cell::new(0));
    let stand_in_paints = paints.clone();
    let (_host, cx) = open(cx, move |_, _| Host {
        path,
        stand_in_paints,
    });
    let before = paints.get();
    settle(cx);
    paints.set(0);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    (before, paints.get())
}

#[gpui::test]
fn the_stand_in_is_drawn_until_the_image_has_loaded_and_never_after(cx: &mut TestAppContext) {
    let path = scratch("loads");
    std::fs::write(&path, PNG).unwrap();
    let (before, after) = paints_after_loading(path, cx);
    assert!(before > 0, "the first frame has no image yet");
    assert_eq!(after, 0, "the loaded image stands alone");
}

#[gpui::test]
fn the_stand_in_stays_when_the_image_cannot_be_loaded(cx: &mut TestAppContext) {
    let path = scratch("missing").with_file_name("absent.png");
    let (before, after) = paints_after_loading(path, cx);
    assert!(before > 0 && after > 0, "{before} {after}");
}
