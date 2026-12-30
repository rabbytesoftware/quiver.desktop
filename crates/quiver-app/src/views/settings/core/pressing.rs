use std::future::Future;

use gpui::Context;
use quiver_state::i18n::Key;
use quiver_state::refused::RefusedPress;
use quiver_state::{Error, Result};

use super::CoreSettings;
use crate::model::AppModel;

impl CoreSettings {
    pub(super) fn press<T: Send + 'static>(
        &self,
        failed: Key,
        work: impl Future<Output = Result<T>> + Send + 'static,
        show: impl FnOnce(&mut Self, Option<T>, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let (app, settings) = (self.app.clone(), cx.weak_entity());
        let model = app.read(cx);
        let (host, answer) = (model.services.host.id(), model.handle().spawn(work));
        cx.spawn(async move |_, cx| {
            let answer = answer.await;
            let answer = answer.unwrap_or_else(|broken| Err(Error::Backend(broken.to_string())));
            let told = answer.inspect_err(|error| {
                app.update(cx, |model, cx| refuse(model, failed, error, cx))
                    .ok();
            });
            settings
                .update(cx, |settings, cx| {
                    settings.show_on(&host, told.ok(), show, cx);
                })
                .ok();
        })
        .detach();
    }

    fn show_on<T>(
        &mut self,
        host: &str,
        done: Option<T>,
        show: impl FnOnce(&mut Self, Option<T>, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) {
        if self.app.read(cx).services.host.id() != host {
            return;
        }
        show(self, done, cx);
        cx.notify();
    }
}

fn refuse(
    model: &mut AppModel,
    failed: Key,
    error: &Error,
    cx: &mut Context<AppModel>,
) {
    let press = RefusedPress::of(model.t(failed), error, &model.translator);
    model.refuse(press, cx);
}
