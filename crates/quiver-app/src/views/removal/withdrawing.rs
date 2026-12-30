use gpui::{App, Entity};
use quiver_state::arrow_details::invoke::Starts;
use quiver_state::arrow_details::reading::Stay;
use tokio::runtime::Handle;

use super::AskedRemoval;
use crate::model::AppModel;

pub(super) fn withdraw_when_it_leaves(
    app: &Entity<AppModel>,
    arrow: String,
    asked: AskedRemoval,
    cx: &mut App,
) {
    let model = app.read(cx);
    let (arrows, starts) = (model.services.arrows.clone(), model.services.starts.clone());
    let (host, handle) = (model.services.host.id(), model.handle().clone());
    let mut rows = arrows.store().subscribe();
    let mut stay = Stay::of(arrows, &arrow);
    let app = app.clone();
    cx.spawn(async move |cx| {
        while asked.is_open() && !is_gone(&stay, &starts, &host, &arrow, &handle).await {
            if rows.changed().await.is_err() {
                return;
            }
            stay.look_again();
        }
        cx.update(|cx| asked.withdraw(&app, cx)).ok();
    })
    .detach();
}

async fn is_gone(
    stay: &Stay,
    starts: &Starts,
    host: &str,
    arrow: &str,
    handle: &Handle,
) -> bool {
    if !stay.is_over() {
        return false;
    }
    let (starts, host, asked) = (starts.clone(), host.to_owned(), arrow.to_owned());
    let asking = handle.spawn(async move { starts.has_left(&host, &asked).await });
    match asking.await {
        Ok(Ok(has_left)) => has_left,
        Ok(Err(err)) => {
            let why = err.without_what_core_said();
            log::warn!("{arrow}: whether it has left could not be read: {why}");
            false
        }
        Err(err) => {
            log::error!("{arrow}: whether it has left could not be asked: {err}");
            false
        }
    }
}
