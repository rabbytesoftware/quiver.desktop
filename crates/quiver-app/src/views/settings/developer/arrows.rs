use gpui::prelude::*;
use gpui::Context;
use quiver_state::i18n::en::settings as keys;
use quiver_state::settings::auto_register::{auto_register_patch, auto_register_reset_patch};
use quiver_state::settings::{AutoRegisterNote, AutoRegisterRow};

use crate::views::settings::rows::{switch, SettingRow, SettingSection};
use crate::views::settings::SettingsView;

const AUTO_REGISTER: &str = "settings.autoregister";

pub(super) fn arrows(
    view: &SettingsView,
    row: &AutoRegisterRow,
    cx: &Context<SettingsView>,
) -> SettingSection {
    let app = view.app.read(cx);
    let label = app.t(keys::ENGINE_AUTO_REGISTER_LABEL);
    let description = match &row.note {
        AutoRegisterNote::Rejected(why) => why.clone(),
        AutoRegisterNote::Pending => app.t(keys::ENGINE_AUTO_REGISTER_PENDING),
        AutoRegisterNote::Normal => app.t(keys::ENGINE_AUTO_REGISTER_DESCRIPTION),
    };
    let (core, reset) = (view.core.clone(), view.core.clone());
    let control = switch(AUTO_REGISTER, label.clone(), row.is_on, move |is_on, cx| {
        core.update(cx, |core, cx| core.patch(auto_register_patch(is_on), cx));
    });
    let row = SettingRow::new(AUTO_REGISTER, label)
        .described(description)
        .reset(row.can_reset, move |_, cx| {
            reset.update(cx, |core, cx| core.patch(auto_register_reset_patch(), cx));
        })
        .child(control);
    SettingSection::new(app.t(keys::ENGINE_AUTO_REGISTER_TITLE)).child(row)
}
