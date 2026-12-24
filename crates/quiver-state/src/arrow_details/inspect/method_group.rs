use super::StepRow;
use crate::arrow_details::banner::{custom_methods, EXECUTE, INSTALL, STOP, UNINSTALL, UPDATE};
use crate::arrow_details::steps::{method_names, steps_of};
use crate::domain::{ArrowDetail, MethodKind};
use crate::i18n::en::arrow_page::inspect as keys;
use crate::i18n::{Params, Translator};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodGroup {
    pub method: String,
    pub title: String,
    pub is_custom: bool,
    pub available: Option<String>,
    pub rows: Vec<StepRow>,
}

fn title(
    method: &str,
    tr: &Translator,
) -> String {
    let key = match method {
        INSTALL => keys::ON_INSTALL,
        UPDATE => keys::ON_UPDATE,
        EXECUTE => keys::ON_START,
        STOP => keys::ON_STOP,
        UNINSTALL => keys::ON_UNINSTALL,
        other => return other.into(),
    };
    tr.t(key)
}

fn available(
    detail: &ArrowDetail,
    platform: &str,
    name: &str,
    tr: &Translator,
) -> Option<String> {
    let method = custom_methods(detail, platform)
        .into_iter()
        .find(|method| method.name == name)?;
    if method.available_in.is_empty() {
        return None;
    }
    let states: Vec<String> = method
        .available_in
        .into_iter()
        .map(|state| state.name().to_string())
        .collect();
    let states = states.join(&tr.t(keys::OR));
    Some(tr.t_with(keys::AVAILABLE, &Params::new().with("states", states)))
}

fn ports(
    detail: &ArrowDetail,
    tr: &Translator,
) -> Vec<StepRow> {
    detail
        .netbridge
        .iter()
        .map(|port| StepRow::of_port(port, tr))
        .collect()
}

impl MethodGroup {
    fn new(
        detail: &ArrowDetail,
        platform: &str,
        (name, kind): (String, MethodKind),
        tr: &Translator,
    ) -> Self {
        let steps = steps_of(detail, platform, &name);
        let mut rows: Vec<StepRow> = steps
            .iter()
            .map(|step| StepRow::of_step(step, tr))
            .collect();
        if name == EXECUTE {
            rows.extend(ports(detail, tr));
        }
        let is_custom = kind == MethodKind::Custom;
        Self {
            title: match is_custom {
                true => name.clone(),
                false => title(&name, tr),
            },
            is_custom,
            available: available(detail, platform, &name, tr),
            rows,
            method: name,
        }
    }

    fn of_ports(
        detail: &ArrowDetail,
        tr: &Translator,
    ) -> Self {
        Self {
            method: String::new(),
            title: tr.t(keys::WHILE_RUNNING),
            is_custom: false,
            available: None,
            rows: ports(detail, tr),
        }
    }

    pub(super) fn all_of(
        detail: &ArrowDetail,
        platform: &str,
        tr: &Translator,
    ) -> Vec<Self> {
        let mut groups: Vec<Self> = method_names(detail, platform)
            .into_iter()
            .map(|method| Self::new(detail, platform, method, tr))
            .filter(|group| group.is_custom || !group.rows.is_empty())
            .collect();
        let shows_ports = groups.iter().any(|group| group.method == EXECUTE);
        if !shows_ports && !detail.netbridge.is_empty() {
            groups.push(Self::of_ports(detail, tr));
        }
        groups
    }
}
