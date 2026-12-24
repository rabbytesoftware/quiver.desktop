use gpui::prelude::*;
use gpui::{div, px, Context, Div, SharedString};
use quiver_state::arrow_details::settings_dialog::SettingsSection;
use quiver_state::domain::ArrowDetail;
use quiver_state::i18n::Translator;
use quiver_ui::{IconName, SectionRow};

use super::{SettingsDialog, SETTINGS};

const WIDTH: f32 = 200.0;
const PADDING_X: f32 = 8.0;
const PADDING_Y: f32 = 10.0;
const ROW_GAP: f32 = 2.0;

fn icon_of(section: SettingsSection) -> IconName {
    match section {
        SettingsSection::General => IconName::Info,
        SettingsSection::Variables => IconName::Gear,
        SettingsSection::Version => IconName::Layers,
        SettingsSection::Extensions => IconName::PuzzlePiece,
        SettingsSection::Dependencies => IconName::ShareNetwork,
    }
}

impl SettingsDialog {
    pub(super) fn navigation(
        &self,
        detail: &ArrowDetail,
        sections: &[SettingsSection],
        shown: SettingsSection,
        tr: &Translator,
        cx: &mut Context<Self>,
    ) -> Div {
        let rows = sections.iter().map(|section| {
            let section = *section;
            let id = format!("{SETTINGS}.{}", section.id());
            let turn = cx.listener(move |dialog, _, _, cx| dialog.turn_to(section, cx));
            let title = section.title(&detail.accepts, tr);
            SectionRow::new(SharedString::from(id), icon_of(section), title, turn)
                .selected(section == shown)
        });
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(ROW_GAP))
            .w(px(WIDTH))
            .px(px(PADDING_X))
            .py(px(PADDING_Y))
            .children(rows)
    }
}
