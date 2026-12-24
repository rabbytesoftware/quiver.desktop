mod controls;
mod saving;
mod text_field;

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, App, Context, Div, Entity, IntoElement, Render, Subscription, Window};
use quiver_state::arrow_details::reading::{became, is_in_the_library, is_out_of_the_library};
use quiver_state::arrow_details::variable_form::{
    applies_from_next_start, form_fields, FormField, VariableDraft,
};
use quiver_state::i18n::en::arrow_page::{arrow_settings as keys, settings};
use quiver_state::i18n::Translator;
use quiver_state::store::ArrowStore;
use quiver_theme::FontFamily;
use quiver_ui::{ActiveQuiver, Palette};

use self::text_field::TextField;
use super::rows::{failed_line, first_heading, line_above_rows, SettingRow};
use crate::bridge::follow_store;
use crate::views::arrow_page::shown_arrow::ShownArrow;

pub struct VariablesSection {
    arrow: Entity<ShownArrow>,
    host: String,
    version: String,
    was_in_library: bool,
    pub(super) draft: VariableDraft,
    fields: Rc<Vec<FormField>>,
    pub(super) texts: BTreeMap<String, TextField>,
    revealed: BTreeSet<String>,
    pub(super) refused: BTreeMap<String, String>,
    pub(super) is_saving: bool,
    _following: Subscription,
}

fn id_of(field: &FormField) -> String {
    format!(
        "arrow.settings.value.{}",
        field.variable.name.to_lowercase()
    )
}

impl VariablesSection {
    pub fn new(
        arrow: Entity<ShownArrow>,
        host: String,
        cx: &mut Context<Self>,
    ) -> Self {
        let saved = arrow.read(cx).app().read(cx).services.saved.clone();
        follow_store(cx, saved.store(), Self::read_again);
        let following = cx.observe(&arrow, |section, _, cx| section.read_again(cx));
        let mut section = Self {
            arrow,
            host,
            version: String::new(),
            was_in_library: false,
            draft: VariableDraft::default(),
            fields: Rc::default(),
            texts: BTreeMap::new(),
            revealed: BTreeSet::new(),
            refused: BTreeMap::new(),
            is_saving: false,
            _following: following,
        };
        section.read_again(cx);
        section
    }

    fn saved_fields(
        &self,
        cx: &App,
    ) -> Vec<FormField> {
        let arrow = self.arrow.read(cx);
        let saved = &arrow.app().read(cx).services.saved;
        arrow
            .detail()
            .map_or_else(Vec::new, |detail| form_fields(&self.host, detail, saved))
    }

    fn is_now(
        &self,
        place: fn(&ArrowStore, &str) -> bool,
        cx: &App,
    ) -> bool {
        let arrow = self.arrow.read(cx);
        let arrows = &arrow.app().read(cx).services.arrows;
        place(arrows, arrow.asked())
    }

    pub fn has_left(
        &self,
        cx: &App,
    ) -> bool {
        self.was_in_library && self.is_now(is_out_of_the_library, cx)
    }

    fn read_again(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.was_in_library |= self.is_now(is_in_the_library, cx);
        let before = self.draft.clone();
        self.follow_the_version(cx);
        self.draft.read_again(self.saved_fields(cx));
        if self.draft != before {
            self.changed(cx);
        }
    }

    fn follow_the_version(
        &mut self,
        cx: &App,
    ) {
        let arrow = self.arrow.read(cx);
        let Some(detail) = arrow.detail() else {
            return;
        };
        let now = detail.namespace.clone();
        let arrows = &arrow.app().read(cx).services.arrows;
        if !became(arrows, &self.version, &now) {
            self.draft.drop_edits();
            self.refused.clear();
        }
        self.version = now;
    }

    fn changed(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.fields = Rc::new(self.draft.fields());
        cx.notify();
    }

    pub fn hide_secrets(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.revealed.clear();
        cx.notify();
    }

    pub fn is_changed(&self) -> bool {
        self.draft.is_changed()
    }

    pub fn can_be_saved(&self) -> bool {
        self.draft.can_be_saved() && !self.is_saving
    }

    pub fn cancel(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.draft.drop_edits();
        self.refused.clear();
        self.changed(cx);
    }

    fn set(
        &mut self,
        name: &str,
        value: &str,
        cx: &mut Context<Self>,
    ) {
        self.draft.set(name, value);
        self.refused.remove(name);
        self.changed(cx);
    }

    fn row(
        &self,
        field: &FormField,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let name = &field.variable.name;
        let refused = self.refused.get(name).cloned();
        let error = field
            .error
            .as_ref()
            .map(|error| error.message())
            .or(refused);
        let mut row = SettingRow::new(name.clone())
            .family(FontFamily::Mono)
            .description(field.variable.description.clone());
        for control in self.controls(field, cx) {
            row = row.control(control);
        }
        let failed = error.map(|message| {
            let id = format!("{}.error", id_of(field));
            failed_line(id, message, palette)
        });
        div().child(row.drawn(palette)).children(failed)
    }

    fn keeps_old_values(
        &self,
        tr: &Translator,
        palette: &Palette,
        cx: &App,
    ) -> Option<Div> {
        let detail = self.arrow.read(cx).detail()?;
        let note = tr.t(settings::FROM_NEXT_START);
        applies_from_next_start(detail.state).then(|| line_above_rows(note, palette))
    }
}

impl Render for VariablesSection {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let tr = self.arrow.read(cx).app().read(cx).translator;
        let fields = self.fields.clone();
        for field in fields.iter() {
            self.keep_the_text(field, &tr, window, cx);
        }
        let rows: Vec<Div> = fields
            .iter()
            .map(|field| self.row(field, &palette, cx))
            .collect();
        div()
            .child(first_heading(tr.t(keys::VARIABLES), &palette))
            .children(self.keeps_old_values(&tr, &palette, cx))
            .children(rows)
    }
}

#[cfg(test)]
mod tests;
