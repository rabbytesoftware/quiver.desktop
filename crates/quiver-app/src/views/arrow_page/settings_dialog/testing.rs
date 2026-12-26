use std::collections::BTreeMap;

use gpui::Entity;
use quiver_state::arrow_details::variable_form::SecretState;
use quiver_state::domain::{ArrowState, RuntimeUpdate};

use super::{open, SettingsDialog, SettingsSection, SETTINGS};
use crate::views::arrow_page::testing::Rig;
use crate::views::starting::testing::{press, wait_for, GAME};

pub const ALONE: [(&str, Option<&str>); 1] = [(GAME, None)];
pub const APPLY: &str = "arrow.settings.apply";
pub const CANCEL: &str = "arrow.settings.cancel";
pub const HOST: &str = "local";

pub async fn turn_to(
    rig: &mut Rig<'_>,
    section: SettingsSection,
) {
    rig.window
        .update(|_, cx| open(&rig.arrow, &mut rig.settings, section, cx));
    let dialog = dialog_of(rig);
    rig.window.run_until_parked();
    let is_installed = rig.arrow.read_with(rig.window, |arrow, _| {
        arrow.detail().unwrap().state.is_installed()
    });
    let is_measured = |dialog: &SettingsDialog| dialog.usage.is_some() == is_installed;
    wait_for(&dialog, rig.window, is_measured).await;
    rig.window.run_until_parked();
}

pub fn is_open(rig: &Rig<'_>) -> bool {
    rig.app
        .read_with(rig.window, |model, _| model.modals.is_open(SETTINGS))
}

pub fn dialog_of(rig: &Rig<'_>) -> Entity<SettingsDialog> {
    rig.app.read_with(rig.window, |model, _| {
        let shown = model.modals.views().last().cloned();
        shown.unwrap().downcast::<SettingsDialog>().unwrap()
    })
}

pub fn is_changed(rig: &Rig<'_>) -> bool {
    dialog_of(rig).read_with(rig.window, |dialog, cx| dialog.is_changed(dialog.asked, cx))
}

pub fn token(rig: &Rig<'_>) -> Option<SecretState> {
    let variables = dialog_of(rig).read_with(rig.window, |dialog, _| dialog.variables.clone());
    variables.read_with(rig.window, |variables, _| {
        let fields = variables.draft.fields();
        let token = fields.iter().find(|field| field.variable.name == "TOKEN");
        token.and_then(|field| field.secret)
    })
}

pub fn type_in(
    rig: &mut Rig<'_>,
    field: &'static str,
    text: &str,
) {
    press(rig.window, field);
    rig.window.simulate_input(text);
    rig.window.run_until_parked();
}

pub fn saved(
    rig: &Rig<'_>,
    name: &str,
) -> Option<String> {
    rig.app.read_with(rig.window, |model, _| {
        let saved = model.services.saved.of(HOST, GAME);
        saved.values.get(name).cloned()
    })
}

pub fn becomes(
    rig: &Rig<'_>,
    state: ArrowState,
) {
    rig.app.read_with(rig.window, |model, _| {
        let update = RuntimeUpdate {
            namespace: GAME.into(),
            state,
            ..RuntimeUpdate::default()
        };
        model.services.arrows.apply_runtime_update(update);
    });
}

pub async fn save(rig: &mut Rig<'_>) {
    press(rig.window, APPLY);
    let variables = dialog_of(rig).read_with(rig.window, |dialog, _| dialog.variables.clone());
    wait_for(&variables, rig.window, |variables| !variables.is_saving).await;
    variables.read_with(rig.window, |variables, _| {
        assert_eq!(variables.refused, BTreeMap::new());
        assert!(!variables.is_changed());
    });
    rig.window.run_until_parked();
}
