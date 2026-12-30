use std::collections::BTreeMap;

use gpui::Context;
use quiver_state::extensions::extensions_of;
use quiver_state::queries::arrow::fetch_dependents_of;

use super::SettingsDialog;
use crate::bridge::spawn_action;

#[derive(Default)]
pub(super) struct Dependents {
    installed: Vec<String>,
    read: BTreeMap<String, Vec<String>>,
}

impl Dependents {
    pub(super) fn read(&self) -> &BTreeMap<String, Vec<String>> {
        &self.read
    }

    pub(super) fn ask_again(&mut self) {
        self.installed.clear();
    }
}

impl SettingsDialog {
    pub(super) fn read_dependents(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let arrow = self.arrow.read(cx);
        let model = arrow.app().read(cx);
        let Some(detail) = arrow.detail() else {
            return;
        };
        let entries = model.services.arrows.entries();
        let installed = entries.iter().filter(|entry| entry.state.is_installed());
        let installed: Vec<String> = installed.map(|entry| entry.namespace.clone()).collect();
        if installed == self.dependents.installed {
            return;
        }
        let extensions = extensions_of(&entries, &detail.namespace)
            .into_iter()
            .map(|extension| extension.namespace)
            .filter(|extension| installed.contains(extension))
            .collect();
        let (api, handle) = (model.services.api.clone(), model.handle().clone());
        let work = async move { fetch_dependents_of(api.as_ref(), extensions).await };
        let asked = installed.clone();
        self.dependents.installed = installed;
        spawn_action(cx, &handle, work, move |dialog, read, cx| {
            if dialog.dependents.installed == asked {
                dialog.dependents.read = read;
                dialog.read_again(cx);
            }
        });
    }
}
