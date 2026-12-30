use serde_json::Value;

use super::Rejection;

#[derive(Clone, PartialEq, Debug)]
pub struct ConfigView {
    pub running: Value,
    pub configured: Value,
    pub defaults: Value,
    pub restart_required: Vec<String>,
    pub corrected: Vec<Rejection>,
}

impl ConfigView {
    pub fn from_json(value: &Value) -> Option<Self> {
        let restart = value.get("restart_required").and_then(Value::as_array);
        let restart = restart.into_iter().flatten().filter_map(Value::as_str);
        Some(Self {
            running: value.get("running")?.clone(),
            configured: value.get("configured")?.clone(),
            defaults: value.get("defaults")?.clone(),
            restart_required: restart.map(str::to_owned).collect(),
            corrected: Rejection::listed_in(value.get("corrected")),
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn view() -> ConfigView {
        ConfigView::from_json(&json!({
            "running": {"logger": {"level": "info"}},
            "configured": {"logger": {"level": "info"}},
            "defaults": {"logger": {"level": "info"}},
            "restart_required": ["netbridge.ephemeral_port_start"],
            "corrected": [{"key": "logger.level", "message": "was trace"}],
        }))
        .unwrap()
    }

    #[test]
    fn the_view_keeps_all_three_configs_the_restart_list_and_corrections() {
        let v = view();
        assert_eq!(v.restart_required, ["netbridge.ephemeral_port_start"]);
        assert_eq!(
            v.corrected,
            [Rejection {
                key: "logger.level".into(),
                message: "was trace".into()
            }]
        );
        assert!(ConfigView::from_json(&json!({"running": {}})).is_none());
    }
}
