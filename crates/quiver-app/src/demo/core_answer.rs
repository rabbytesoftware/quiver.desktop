use quiver_state::settings::{ConfigView, EngineState};
use serde_json::json;

use super::settings::config;

const CORE_ANSWER: &str = "QUIVER_DEMO_CORE";
const NO_ANSWER: &str = "Quiver Core didn't answer in time";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoreAnswer {
    Usual,
    Current,
    Outdated,
    Changed,
    Failed,
    Waiting,
}

impl CoreAnswer {
    pub fn from_environment() -> Self {
        Self::named(&std::env::var(CORE_ANSWER).unwrap_or_default())
    }

    fn named(name: &str) -> Self {
        match name {
            "current" => Self::Current,
            "outdated" => Self::Outdated,
            "changed" => Self::Changed,
            "failed" => Self::Failed,
            "waiting" => Self::Waiting,
            _ => Self::Usual,
        }
    }

    pub fn engine(self) -> EngineState {
        let mut engine = EngineState::default();
        match self {
            Self::Usual | Self::Current | Self::Outdated => engine.loaded(Ok(config())),
            Self::Changed => engine.loaded(Ok(changed())),
            Self::Failed => engine.loaded(Err(NO_ANSWER.into())),
            Self::Waiting => engine.begin_load(),
        }
        engine
    }
}

fn changed() -> ConfigView {
    let mut view = config();
    view.configured["netbridge"]["ephemeral_port_start"] = json!(8000);
    view.configured["netbridge"]["ephemeral_port_end"] = json!(9000);
    view.configured["logger"] = json!({"enabled": false, "level": "debug"});
    view.configured["arrows"]["self_update_channel"] = json!("stable");
    view.configured["search"]["per_provider_limit"] = json!(50);
    view.restart_required = vec!["netbridge.ephemeral_port_start".into()];
    view
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_gives_the_state_of_the_settings_it_stands_for() {
        let is_told = |name: &str| {
            let engine = CoreAnswer::named(name).engine();
            (
                engine.loading,
                engine.view.is_some(),
                engine.error.is_some(),
            )
        };
        let told = ["", "current", "outdated", "changed", "failed", "waiting"].map(is_told);
        let answered = (false, true, false);
        let (failed, waiting) = ((false, false, true), (true, false, false));
        let wanted = [answered, answered, answered, answered, failed, waiting];
        assert_eq!(told, wanted);
    }
}
