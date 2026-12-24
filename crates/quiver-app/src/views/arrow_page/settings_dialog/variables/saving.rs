use gpui::{App, Context, Entity, WeakEntity};
use quiver_state::arrow_details::variable_form::SavedChanges;
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::Params;
use quiver_state::Error;
use quiver_ui::ToastKind;

use super::VariablesSection;
use crate::model::AppModel;
use crate::views::arrow_page::settings_dialog::SETTINGS;

const NAMES: &str = ", ";

fn tell(
    model: &mut AppModel,
    name: &str,
    written: &SavedChanges,
    cx: &mut Context<AppModel>,
) {
    let not_saved = written.not_saved();
    if not_saved.is_empty() {
        return;
    }
    let params = Params::new()
        .with("variables", not_saved.join(NAMES))
        .with("name", name);
    let line = model.translator.t_with(keys::NOT_SAVED, &params);
    model.show_toast(ToastKind::Error, line, cx);
}

fn ended(
    app: &Entity<AppModel>,
    section: &WeakEntity<VariablesSection>,
    name: &str,
    written: SavedChanges,
    cx: &mut App,
) {
    for (variable, reason) in &written.failed {
        log::warn!("{name}: {variable} could not be saved: {reason}");
    }
    let section = section.upgrade();
    let has_a_row = section
        .as_ref()
        .is_some_and(|section| section.read(cx).has_rows_for(&written.not_saved()));
    let is_said_in_its_row = has_a_row && app.read(cx).modals.is_open(SETTINGS);
    if !is_said_in_its_row {
        app.update(cx, |model, cx| tell(model, name, &written, cx));
    }
    if let Some(section) = section {
        section.update(cx, |section, cx| section.written(written, cx));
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

    fn has_rows_for(
        &self,
        names: &[&str],
    ) -> bool {
        let has_row = |name: &&str| self.fields.iter().any(|field| field.variable.name == *name);
        names.iter().all(has_row)
    }

    fn written(
        &mut self,
        written: SavedChanges,
        cx: &mut Context<Self>,
    ) {
        for (name, value) in &written.done {
            self.draft.drop_edit(name, value);
        }
        self.refused = written.failed;
        self.is_saving = false;
        self.read_again(cx);
        self.changed(cx);
    }
}
