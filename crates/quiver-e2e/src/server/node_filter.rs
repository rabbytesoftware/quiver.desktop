use serde_json::Value;

use crate::protocol::Node;

pub(super) struct NodeFilter {
    id: Option<String>,
    prefix: Option<String>,
    label_contains: Option<String>,
    state_contains: Option<String>,
    y_lt: Option<f32>,
    y_gt: Option<f32>,
    enabled: Option<bool>,
}

impl NodeFilter {
    pub(super) fn from_params(p: &Value) -> Self {
        let text = |k: &str| p[k].as_str().map(String::from);
        Self {
            id: text("id"),
            prefix: text("prefix"),
            label_contains: text("label_contains"),
            state_contains: text("state_contains"),
            y_lt: p["y_lt"].as_f64().map(|v| v as f32),
            y_gt: p["y_gt"].as_f64().map(|v| v as f32),
            enabled: p["enabled"].as_bool(),
        }
    }

    pub(super) fn matches(
        &self,
        n: &Node,
    ) -> bool {
        self.id.as_ref().is_none_or(|id| &n.id == id)
            && self
                .prefix
                .as_ref()
                .is_none_or(|p| n.id.starts_with(p.as_str()))
            && self
                .label_contains
                .as_ref()
                .is_none_or(|t| n.label.contains(t.as_str()))
            && self
                .state_contains
                .as_ref()
                .is_none_or(|t| n.state.contains(t.as_str()))
            && self.y_lt.is_none_or(|y| n.y < y)
            && self.y_gt.is_none_or(|y| n.y > y)
            && self.enabled.is_none_or(|e| n.enabled == e)
    }
}
