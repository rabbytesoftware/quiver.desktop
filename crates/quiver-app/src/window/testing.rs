use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    App, AppContext as _, Context, Entity, Render, TestAppContext, VisualTestContext, Window,
};
use gpui_component::Root;
use quiver_theme::gradient::Backing;
use quiver_theme::{Mode, Tokens};

pub fn wear(
    cx: &mut App,
    mode: Mode,
) {
    let tokens = Tokens::neutral(mode, Backing::Opaque);
    quiver_ui::install(cx, mode, Backing::Opaque, &tokens);
}

pub fn rooted<V: Render + 'static>(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) -> (Entity<V>, &mut VisualTestContext) {
    let slot: Rc<RefCell<Option<Entity<V>>>> = Rc::default();
    let built = slot.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|cx| build(window, cx));
        built.borrow_mut().replace(view.clone());
        Root::new(view, window, cx)
    });
    let view = slot.borrow_mut().take().unwrap();
    (view, cx)
}
