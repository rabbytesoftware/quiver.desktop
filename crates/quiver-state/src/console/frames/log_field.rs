use serde_json::Value;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LogField {
    pub key: String,
    pub value: Value,
}

impl LogField {
    pub fn text(&self) -> String {
        match &self.value {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn text_reads_without_quotes_and_everything_else_as_its_json() {
        for (value, wanted) in [
            (json!("1.8s"), "1.8s"),
            (json!(3), "3"),
            (json!(true), "true"),
            (json!(null), "null"),
            (json!({"a": 1}), r#"{"a":1}"#),
        ] {
            let field = LogField {
                key: "k".into(),
                value,
            };
            assert_eq!(field.text(), wanted);
        }
    }
}
