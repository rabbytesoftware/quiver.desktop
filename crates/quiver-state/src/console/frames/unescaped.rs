use serde_json::Value;

use crate::console::escapes::without_escapes;

pub(super) fn read_without_escapes(value: &Value) -> Value {
    match value {
        Value::String(text) => without_escapes(text).into(),
        Value::Array(values) => values.iter().map(read_without_escapes).collect(),
        Value::Object(fields) => {
            let read = |(key, value): (&String, &Value)| {
                (without_escapes(key), read_without_escapes(value))
            };
            fields.iter().map(read).collect()
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => value.clone(),
    }
}
