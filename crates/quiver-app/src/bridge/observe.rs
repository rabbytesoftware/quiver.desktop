use gpui::Context;
use quiver_state::observable::Store;

pub fn follow_store<V: 'static, T: 'static>(
    cx: &mut Context<V>,
    store: &Store<T>,
    follow: impl Fn(&mut V, &mut Context<V>) + 'static,
) {
    let mut revisions = store.subscribe();
    cx.spawn(async move |view, cx| {
        while revisions.changed().await.is_ok() {
            if view.update(cx, |view, cx| follow(view, cx)).is_err() {
                break;
            }
        }
    })
    .detach();
}

pub fn observe_store<V: 'static, T: 'static>(
    cx: &mut Context<V>,
    store: &Store<T>,
) {
    follow_store(cx, store, |_, cx| cx.notify());
}
