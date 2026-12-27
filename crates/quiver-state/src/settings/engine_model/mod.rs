mod auto_register_note;
mod auto_register_row;
mod channel_row;
mod configs;
mod logs_rows;
mod port_field;
mod port_row;
#[cfg(test)]
mod tests;

use self::configs::Configs;
use super::auto_register::{auto_register_rejection, is_auto_register_on};
use super::log_level::normalise_level;
use super::{ConfigView, EngineState, Rejection};

pub use auto_register_note::AutoRegisterNote;
pub use auto_register_row::AutoRegisterRow;
pub use channel_row::ChannelRow;
pub use logs_rows::LogsRows;
pub use port_field::PortField;
pub use port_row::PortRow;

const PORTS: &str = "netbridge";
const LOGS_ON_DISK: [&str; 2] = ["logger", "enabled"];
const LOG_LEVEL: [&str; 2] = ["logger", "level"];
const CHANNEL: [&str; 2] = ["arrows", "self_update_channel"];
const USUAL_LEVEL: &str = "info";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EngineModel {
    pub patch_error: Option<String>,
    pub corrected: Option<String>,
    pub is_restart_required: bool,
    pub ports: [PortRow; 2],
    pub logs: LogsRows,
    pub channel: ChannelRow,
    pub auto_register: AutoRegisterRow,
}

pub fn build_engine_model(state: &EngineState) -> Option<EngineModel> {
    let configs = Configs::of(state)?;
    let view = configs.view();
    Some(EngineModel {
        patch_error: state.patch_error.clone(),
        corrected: corrected_list(&view.corrected),
        is_restart_required: !view.restart_required.is_empty(),
        ports: PortField::ALL.map(|field| port_row(field, &configs)),
        logs: logs_rows(&configs),
        channel: channel_row(&configs),
        auto_register: auto_register_row(view, &state.rejected),
    })
}

pub fn corrected_list(corrected: &[Rejection]) -> Option<String> {
    let named = corrected
        .iter()
        .map(|setting| format!("{} ({})", setting.key, setting.message))
        .collect::<Vec<_>>();
    (!named.is_empty()).then(|| named.join(", "))
}

fn port_row(
    field: PortField,
    configs: &Configs<'_>,
) -> PortRow {
    let path = [PORTS, field.key()];
    PortRow {
        field,
        value: configs.number(path),
        can_reset: configs.differs(path),
        problem: configs.problem(path),
    }
}

fn logs_rows(configs: &Configs<'_>) -> LogsRows {
    LogsRows {
        is_on_disk: configs.is_on(LOGS_ON_DISK),
        can_reset_disk: configs.differs(LOGS_ON_DISK),
        level: normalise_level(configs.text(LOG_LEVEL).unwrap_or(USUAL_LEVEL)),
        can_reset_level: configs.differs(LOG_LEVEL),
        level_problem: configs.problem(LOG_LEVEL),
    }
}

fn channel_row(configs: &Configs<'_>) -> ChannelRow {
    let channel = configs.text(CHANNEL).filter(|channel| !channel.is_empty());
    ChannelRow {
        channel: channel.map(str::to_owned),
        is_pending: configs.is_pending(CHANNEL),
        can_reset: configs.differs(CHANNEL),
        problem: configs.problem(CHANNEL),
    }
}

fn auto_register_row(
    view: &ConfigView,
    rejected: &[Rejection],
) -> AutoRegisterRow {
    let is_on = is_auto_register_on(&view.configured);
    let is_pending = is_on != is_auto_register_on(&view.running);
    let note = match (auto_register_rejection(rejected), is_pending) {
        (Some(reason), _) => AutoRegisterNote::Rejected(reason.to_owned()),
        (None, true) => AutoRegisterNote::Pending,
        (None, false) => AutoRegisterNote::Normal,
    };
    AutoRegisterRow {
        is_on,
        can_reset: is_on != is_auto_register_on(&view.defaults),
        note,
    }
}
