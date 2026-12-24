use crate::arrow_details::version::channel::ChannelSelection;
use crate::arrow_details::version::switch::is_older;
use crate::arrow_details::version::SwitchAffordance;
use crate::domain::ArrowDetail;
use crate::i18n::en::arrow_page::{arrow_settings as keys, settings};
use crate::i18n::{Params, Translator};

const SEPARATOR: &str = " · ";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VersionPanel {
    pub following: String,
    pub can_pick: bool,
    pub target: Option<String>,
    pub note: Option<String>,
    pub older: Option<String>,
}

fn following(detail: &ArrowDetail) -> String {
    let (version, selector) = (&detail.resolved_ref, &detail.selector);
    if version.is_empty() || version == selector {
        return selector.clone();
    }
    format!("{version}{SEPARATOR}{selector}")
}

impl VersionPanel {
    pub fn of(
        detail: &ArrowDetail,
        affordance: SwitchAffordance,
        picked: &ChannelSelection,
        tr: &Translator,
    ) -> Self {
        let can_pick = affordance == SwitchAffordance::Enabled;
        let target = picked
            .selector()
            .filter(|selector| can_pick && *selector != detail.selector);
        let note = target.as_ref().map(|to| {
            let named = |selector: &str| format!("{} {selector}", detail.name);
            let params = Params::new()
                .with("from", named(&detail.selector))
                .with("to", named(to));
            tr.t_with(keys::SWITCH_NOTE, &params)
        });
        let is_older = target.is_some()
            && picked
                .selected_version()
                .is_some_and(|version| is_older(picked.channels(), version, &detail.resolved_ref));
        Self {
            following: following(detail),
            can_pick,
            target,
            note,
            older: is_older.then(|| tr.t(settings::OLDER_DATA)),
        }
    }
}
