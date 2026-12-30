use gpui::{App, Context, Entity, WeakEntity};
use quiver_state::arrow_details::variable_form::SavedChanges;
use quiver_state::Error;

use super::VariablesSection;
use crate::model::AppModel;

fn ended(
    app: &Entity<AppModel>,
    section: &WeakEntity<VariablesSection>,
    name: &str,
    written: SavedChanges,
    cx: &mut App,
) {
    for (variable, reason) in &written.failed {
        let reason = reason.without_what_core_said();
        log::warn!("{name}: {variable} could not be saved: {reason}");
    }
    if let Some(refusal) = written.refusal(name, &app.read(cx).translator) {
        app.update(cx, |model, cx| model.refuse(refusal, cx));
    }
    if let Some(section) = section.upgrade() {
        section.update(cx, |section, cx| section.written(&written, cx));
    }
}

impl VariablesSection {
    pub fn save(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let may_save = self.can_be_saved() && !self.has_left(cx);
        let arrow = self.arrow.read(cx);
        let Some(detail) = arrow.detail().filter(|_| may_save) else {
            return;
        };
        let (app, name) = (arrow.app().clone(), detail.name.clone());
        let model = app.read(cx);
        let saved = &model.services.saved;
        let saving = saved.start_saving(&self.host, &detail.namespace);
        let changes = self.draft.changes();
        let (starts, host) = (model.services.starts.clone(), self.host.clone());
        let (namespace, has_no_row) = (detail.namespace.clone(), self.stay.is_over());
        let work = async move {
            let left = match has_no_row {
                true => starts.has_left(&host, &namespace).await,
                false => Ok(false),
            };
            match left {
                Ok(false) => SavedChanges::write(&saving, changes).await,
                Ok(true) => SavedChanges::refused(changes, &Error::ArrowGone),
                Err(err) => SavedChanges::refused(changes, &err),
            }
        };
        let writing = model.handle().spawn(work);
        self.is_saving = true;
        cx.notify();
        cx.spawn(async move |section, cx| {
            let Ok(written) = writing.await else {
                return;
            };
            cx.update(|cx| ended(&app, &section, &name, written, cx))
                .ok();
        })
        .detach();
    }

    fn written(
        &mut self,
        written: &SavedChanges,
        cx: &mut Context<Self>,
    ) {
        for (name, value) in &written.done {
            self.draft.drop_edit(name, value);
        }
        self.is_saving = false;
        self.read_again(cx);
        self.changed(cx);
    }
}
