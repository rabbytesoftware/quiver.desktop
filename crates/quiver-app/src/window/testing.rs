use gpui::{
    App, AppContext as _, Bounds, Context, Entity, Render, TestAppContext, VisualTestContext,
    Window, WindowBounds, WindowOptions,
};
use quiver_theme::gradient::Backing;
use quiver_theme::{Mode, Tokens};
use quiver_ui::window_root;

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
    let bounds = cx.update(|cx| Bounds::maximized(None, cx));
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        ..WindowOptions::default()
    };
    let (view, window) = cx.update(|cx| {
        let mut built = None;
        let root = |window: &mut Window, cx: &mut App| {
            let view = cx.new(|cx| build(window, cx));
            built = Some(view.clone());
            window_root(view, window, cx)
        };
        let window = cx.open_window(options, root).unwrap();
        (built.unwrap(), window)
    });
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    (view, cx)
}
