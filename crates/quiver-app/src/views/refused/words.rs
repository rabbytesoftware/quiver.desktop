use quiver_state::i18n::en::arrow_page::arrow_settings::CANCEL;
use quiver_state::i18n::en::arrowapp::DIALOG_AGREE;
use quiver_state::i18n::Translator;
use quiver_state::refused::{RefusedPress, WayOn};
use quiver_ui::{AlertNotice, AlertRequest, AlertRole};

pub(super) fn notice_of(
    press: &RefusedPress,
    tr: &Translator,
) -> AlertNotice {
    AlertNotice {
        title: press.title.clone().into(),
        message: press.reason.clone().map(Into::into),
        agree: tr.t(DIALOG_AGREE).into(),
    }
}

pub(super) fn question_of(
    press: &RefusedPress,
    way_on: &WayOn,
    tr: &Translator,
) -> AlertRequest {
    AlertRequest {
        title: press.title.clone().into(),
        message: press.reason.clone().unwrap_or_default().into(),
        cancel: tr.t(CANCEL).into(),
        go: way_on.label(tr).into(),
        role: AlertRole::Accept,
    }
}
