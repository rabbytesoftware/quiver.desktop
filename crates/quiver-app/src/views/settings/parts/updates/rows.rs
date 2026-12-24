use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Context, Entity, Window};
use quiver_state::extensions::version_shown;
use quiver_state::i18n::en::{arrow, settings as keys};
use quiver_state::i18n::Translator;
use quiver_state::settings::core_update::{CoreUpdateNote, CoreUpdateRows};
use quiver_ui::inspect::Kind;
use quiver_ui::{ActiveQuiver, ButtonVariant, Palette};

use super::Which;
use crate::views::settings::parts::rows::{probed, row, small_button};
use crate::views::settings::SettingsView;

struct Shown {
    view: Entity<SettingsView>,
    which: Which,
    rows: CoreUpdateRows,
    palette: Palette,
    tr: Translator,
}

impl Shown {
    fn button(
        &self,
        name: &str,
        label: String,
        variant: ButtonVariant,
        is_enabled: bool,
        press: fn(&mut SettingsView, Which, &mut Context<SettingsView>),
    ) -> AnyElement {
        let (view, which) = (self.view.clone(), self.which);
        small_button(
            &format!("{}.{name}", which.id()),
            label,
            variant,
            is_enabled,
            move |_: &mut Window, cx: &mut App| view.update(cx, |view, cx| press(view, which, cx)),
        )
    }

    fn retry_button(&self) -> Option<AnyElement> {
        let press = match self.rows.retry_is_update {
            true => SettingsView::run_update,
            false => SettingsView::recheck,
        };
        let label = self.tr.t(arrow::UPDATE_RETRY);
        self.rows
            .show_retry
            .then(|| self.button("retry", label, ButtonVariant::Outline, true, press))
    }

    fn check_button(&self) -> AnyElement {
        self.button(
            "check",
            self.tr.t(keys::ENGINE_SELF_UPDATE_CHECK),
            ButtonVariant::Outline,
            self.rows.check_enabled,
            SettingsView::recheck,
        )
    }

    fn update_button(&self) -> Option<AnyElement> {
        let is_enabled = self.rows.update_enabled;
        let label = self.tr.t(match is_enabled {
            true => arrow::ACTION_UPDATE,
            false => arrow::ACTION_UPDATING,
        });
        let press = SettingsView::run_update;
        self.rows
            .show_update
            .then(|| self.button("update", label, ButtonVariant::Default, is_enabled, press))
    }

    fn note(&self) -> Option<String> {
        match &self.rows.note {
            CoreUpdateNote::Failure(message) => Some(message.clone()),
            CoreUpdateNote::Restarts => Some(self.tr.t(keys::ENGINE_SELF_UPDATE_RESTARTS)),
            CoreUpdateNote::FailedRun(detail) => detail.clone(),
            CoreUpdateNote::None => None,
        }
    }

    fn version_row(
        &self,
        name: &str,
        label: String,
        version: String,
    ) -> AnyElement {
        let id = format!("{}.{name}", self.which.id());
        let text = div()
            .text_size(px(13.))
            .text_color(self.palette.foreground)
            .child(version.clone());
        let value = probed(
            text,
            format!("{id}.value"),
            Kind::Text,
            version.into(),
            String::new(),
        );
        row(&self.palette, &id, label, None, vec![value])
    }

    fn actions_row(&self) -> AnyElement {
        let controls = [
            self.retry_button(),
            Some(self.check_button()),
            self.update_button(),
        ];
        row(
            &self.palette,
            &format!("{}.actions", self.which.id()),
            self.tr.t(keys::ENGINE_SELF_UPDATE_CHECK),
            self.note().map(Into::into),
            controls.into_iter().flatten().collect(),
        )
    }

    fn installed_row(&self) -> AnyElement {
        let unknown = || self.tr.t(keys::ENGINE_SELF_UPDATE_UNKNOWN);
        let version = self.rows.installed.clone().unwrap_or_else(unknown);
        let label = self.tr.t(keys::ENGINE_SELF_UPDATE_INSTALLED);
        self.version_row("installed", label, version)
    }

    fn available_row(&self) -> AnyElement {
        let current = || self.tr.t(keys::ENGINE_SELF_UPDATE_CURRENT);
        let version = self.rows.available.clone().unwrap_or_else(current);
        let label = self.tr.t(keys::ENGINE_SELF_UPDATE_AVAILABLE);
        self.version_row("available", label, version)
    }
}

pub fn update_rows(
    view: &mut SettingsView,
    which: Which,
    cx: &mut Context<SettingsView>,
) -> Vec<AnyElement> {
    let entries = view.app.read(cx).services.arrows.entries();
    let Some(found) = version_shown(&entries, which.namespace()) else {
        return Vec::new();
    };
    view.read_last_run(which, found, cx);
    let shown = Shown {
        view: cx.entity(),
        which,
        rows: view.card(which, cx).rows(found),
        palette: cx.quiver().palette,
        tr: view.app.read(cx).translator,
    };
    vec![
        shown.installed_row(),
        shown.available_row(),
        shown.actions_row(),
    ]
}
