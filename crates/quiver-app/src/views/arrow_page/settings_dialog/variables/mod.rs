mod controls;
mod text_field;

use std::collections::{BTreeMap, BTreeSet};

use gpui::prelude::*;
use gpui::{div, px, Context, Div, Entity, IntoElement, Render, Subscription, Window};
use quiver_state::arrow_details::variable_form::{
    applies_from_next_start, form_fields, FormField, SavedChanges, VariableDraft,
};
use quiver_state::i18n::en::arrow_page::{arrow_settings as keys, settings};
use quiver_state::i18n::Translator;
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, Palette};

use self::text_field::TextField;
use super::rows::{first_heading, value, SettingRow};
use crate::bridge::{follow_store, spawn_action};
use crate::views::arrow_page::shown_arrow::ShownArrow;

const ERROR: f32 = 11.5;
const ERROR_BELOW: f32 = 8.0;
const ERROR_ABOVE: f32 = -4.0;

pub struct VariablesSection {
    arrow: Entity<ShownArrow>,
    host: String,
    pub(super) draft: VariableDraft,
    texts: BTreeMap<String, TextField>,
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
            draft: VariableDraft::default(),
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
        cx: &gpui::App,
    ) -> Vec<FormField> {
        let arrow = self.arrow.read(cx);
        let saved = &arrow.app().read(cx).services.saved;
        arrow
            .detail()
            .map_or_else(Vec::new, |detail| form_fields(&self.host, detail, saved))
    }

    fn read_again(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let before = self.draft.clone();
        self.draft.read_again(self.saved_fields(cx));
        if self.draft != before {
            cx.notify();
        }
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
        cx.notify();
    }

    pub fn save(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let arrow = self.arrow.read(cx);
        let Some(detail) = arrow.detail().filter(|_| self.can_be_saved()) else {
            return;
        };
        let model = arrow.app().read(cx);
        let (settings, handle) = (model.services.saved.clone(), model.handle().clone());
        let (host, namespace) = (self.host.clone(), detail.namespace.clone());
        let changes = self.draft.changes();
        self.is_saving = true;
        cx.notify();
        let work = async move { SavedChanges::write(&settings, &host, &namespace, changes).await };
        spawn_action(cx, &handle, work, Self::written);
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
        cx.notify();
    }

    fn set(
        &mut self,
        name: &str,
        value: &str,
        cx: &mut Context<Self>,
    ) {
        self.draft.set(name, value);
        self.refused.remove(name);
        cx.notify();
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
            div()
                .relative()
                .flex()
                .justify_end()
                .mt(px(ERROR_ABOVE))
                .pb(px(ERROR_BELOW))
                .text_size(px(ERROR))
                .line_height(px(ERROR))
                .text_color(palette.destructive)
                .child(message.clone())
                .child(probe(id, Kind::Text, message, true, ""))
        });
        div().child(row.drawn(palette)).children(failed)
    }

    fn keeps_old_values(
        &self,
        tr: &Translator,
        palette: &Palette,
        cx: &gpui::App,
    ) -> Option<Div> {
        let detail = self.arrow.read(cx).detail()?;
        let note = tr.t(settings::FROM_NEXT_START);
        applies_from_next_start(detail.state).then(|| value(note, palette))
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
        let fields = self.draft.fields();
        for field in &fields {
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
