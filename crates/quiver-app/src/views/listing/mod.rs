#[cfg(test)]
pub mod testing;

use gpui::{Context, Entity};

use crate::bridge::follow_store;
use crate::model::AppModel;

pub fn follow_listing<V: 'static>(
    cx: &mut Context<V>,
    app: &Entity<AppModel>,
    refresh: fn(&mut V, &mut Context<V>),
) {
    let mut followed = app.read(cx).lists_only_for();
    let changed = move |view: &mut V, app: Entity<AppModel>, cx: &mut Context<V>| {
        let listed = app.read(cx).lists_only_for();
        if listed == followed {
            return;
        }
        followed = listed;
        refresh(view, cx);
    };
    cx.observe(app, changed).detach();
    let host = app.read(cx).services.host.store().clone();
    follow_store(cx, &host, move |view, cx| {
        refresh(view, cx);
        cx.notify();
    });
}
