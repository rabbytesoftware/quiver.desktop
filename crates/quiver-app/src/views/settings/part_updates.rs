use gpui::{App, Entity, SharedString};
use quiver_state::i18n::en::{arrow, settings as keys};
use quiver_state::i18n::Translator;
use quiver_state::settings::{QuiverPart, UpdateNote, UpdateRows, UpdateStep};
use quiver_ui::{Button, IconName};

use super::core::CoreSettings;
use super::rows::action_button;

pub(super) fn words_of(
    note: &UpdateNote,
    translator: &Translator,
) -> Option<SharedString> {
    match note {
        UpdateNote::Failure(message) => Some(message.clone().into()),
        UpdateNote::FailedRun(detail) => detail.clone().map(Into::into),
        UpdateNote::UpToDate => Some(translator.t(keys::ENGINE_SELF_UPDATE_CURRENT).into()),
        UpdateNote::None => None,
    }
}

pub(super) struct PartUpdates<'a> {
    pub id: &'static str,
    pub part: QuiverPart,
    pub rows: &'a UpdateRows,
    pub core: &'a Entity<CoreSettings>,
    pub translator: Translator,
}

impl PartUpdates<'_> {
    pub fn check_button(&self) -> Button {
        let label = self.translator.t(keys::ENGINE_SELF_UPDATE_CHECK);
        self.button(
            "check",
            label,
            IconName::ArrowClockwise,
            self.rows.can_check,
            UpdateStep::Check,
        )
    }

    pub fn retry_button(&self) -> Option<Button> {
        let step = self.rows.retry?;
        let label = self.translator.t(arrow::UPDATE_RETRY);
        Some(self.button("retry", label, IconName::ArrowClockwise, true, step))
    }

    pub fn update_button(&self) -> Option<Button> {
        self.rows.available.as_ref()?;
        let can_update = self.rows.can_update;
        let label = self.translator.t(match can_update {
            true => arrow::ACTION_UPDATE,
            false => arrow::ACTION_UPDATING,
        });
        Some(self.button(
            "update",
            label,
            IconName::DownloadSimple,
            can_update,
            UpdateStep::Update,
        ))
    }

    fn button(
        &self,
        name: &str,
        label: String,
        icon: IconName,
        is_enabled: bool,
        step: UpdateStep,
    ) -> Button {
        let (core, part) = (self.core.clone(), self.part);
        let act = move |_: &mut gpui::Window, cx: &mut App| {
            core.update(cx, |core, cx| core.take(step, part, cx));
        };
        action_button(format!("{}.{name}", self.id), icon, label, is_enabled, act)
    }
}
