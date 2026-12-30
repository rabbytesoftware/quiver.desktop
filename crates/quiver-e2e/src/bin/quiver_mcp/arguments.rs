use serde_json::Value;

pub struct Arguments<'a>(pub &'a Value);

impl Arguments<'_> {
    pub fn text(
        &self,
        key: &str,
    ) -> &str {
        self.0[key].as_str().unwrap_or_default()
    }

    pub fn optional_text(
        &self,
        key: &str,
    ) -> Option<&str> {
        self.0[key].as_str()
    }

    pub fn count_or(
        &self,
        key: &str,
        default: u64,
    ) -> u64 {
        self.0[key].as_u64().unwrap_or(default)
    }

    pub fn distance(
        &self,
        key: &str,
    ) -> f32 {
        self.0[key].as_f64().unwrap_or(0.0) as f32
    }

    pub fn is_yes_unless_said(
        &self,
        key: &str,
    ) -> bool {
        self.0[key].as_bool().unwrap_or(true)
    }

    pub fn pairs(
        &self,
        key: &str,
    ) -> Vec<(String, String)> {
        let entries = self.0[key].as_object().into_iter().flatten();
        entries
            .map(|(name, value)| (name.clone(), value.as_str().unwrap_or_default().to_string()))
            .collect()
    }
}
