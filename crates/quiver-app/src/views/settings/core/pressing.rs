use std::future::Future;

use gpui::Context;
use quiver_state::i18n::Key;
use quiver_state::refused::RefusedPress;
use quiver_state::Result;

use super::CoreSettings;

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
            let Ok(answer) = answer.await else {
                return;
            };
            let told = app.update(cx, |model, cx| {
                if let Err(error) = &answer {
                    let title = model.t(failed);
                    model.refuse(RefusedPress::of(title, error, &model.translator), cx);
                }
                model.services.host.id() == host
            });
            if told.is_ok_and(|is_here| is_here) {
                settings
                    .update(cx, |settings, cx| {
                        show(settings, answer.ok(), cx);
                        cx.notify();
                    })
                    .ok();
            }
        })
        .detach();
    }
}
