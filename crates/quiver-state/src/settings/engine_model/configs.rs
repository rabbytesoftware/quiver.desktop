use serde_json::Value;

use crate::settings::{ConfigView, EngineState};

pub(super) struct Configs<'a> {
    state: &'a EngineState,
    view: &'a ConfigView,
}

impl<'a> Configs<'a> {
    pub fn of(state: &'a EngineState) -> Option<Self> {
        let view = state.view.as_ref()?;
        Some(Self { state, view })
    }

    pub fn view(&self) -> &'a ConfigView {
        self.view
    }

    pub fn number(
        &self,
        [section, key]: [&str; 2],
    ) -> Option<i64> {
        self.configured([section, key])?.as_i64()
    }

    pub fn text(
        &self,
        path: [&str; 2],
    ) -> Option<&'a str> {
        self.configured(path)?.as_str()
    }

    pub fn is_on(
        &self,
        path: [&str; 2],
    ) -> bool {
        self.configured(path)
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    pub fn differs(
        &self,
        [section, key]: [&str; 2],
    ) -> bool {
        let default = self.view.defaults.get(section).and_then(|it| it.get(key));
        self.configured([section, key]) != default
    }

    pub fn is_pending(
        &self,
        [section, key]: [&str; 2],
    ) -> bool {
        let running = self.view.running.get(section).and_then(|it| it.get(key));
        self.configured([section, key]) != running
    }

    pub fn problem(
        &self,
        [section, key]: [&str; 2],
    ) -> Option<String> {
        let why = self.state.why(&format!("{section}.{key}"))?;
        Some(why.to_owned())
    }

    fn configured(
        &self,
        [section, key]: [&str; 2],
    ) -> Option<&'a Value> {
        self.view.configured.get(section)?.get(key)
    }
}
