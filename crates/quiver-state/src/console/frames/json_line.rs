use serde_json::Value;

use super::LogRecord;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct JsonLine {
    pub key: String,
    pub value: String,
}

impl JsonLine {
    fn new(
        key: &str,
        value: &Value,
    ) -> Self {
        Self {
            key: key.to_owned(),
            value: value.to_string(),
        }
    }

    fn of_text(
        key: &str,
        text: &str,
    ) -> Self {
        Self::new(key, &Value::from(text))
    }
}

pub fn json_lines(record: &LogRecord) -> Vec<JsonLine> {
    let mut lines = vec![
        JsonLine::of_text("time", &record.iso),
        JsonLine::of_text("level", record.level.name()),
    ];
    if !record.component.is_empty() {
        lines.push(JsonLine::of_text("component", &record.component));
    }
    lines.push(JsonLine::of_text("msg", &record.msg));
    let fields = record.fields.iter();
    lines.extend(fields.map(|field| JsonLine::new(&field.key, &field.value)));
    lines
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::console::frames::{LogField, LogLevel};

    #[test]
    fn a_record_reads_as_the_json_the_core_sent() {
        let field = |key: &str, value| LogField {
            key: key.into(),
            value,
        };
        let record = LogRecord {
            seq: 1,
            iso: "t".into(),
            level: LogLevel::Info,
            component: "c".into(),
            msg: "hi".into(),
            fields: vec![
                field("b", json!(false)),
                field("n", json!(2)),
                field("s", json!("x")),
            ],
        };
        let unnamed = LogRecord {
            component: String::new(),
            fields: Vec::new(),
            ..record.clone()
        };
        let line = |key: &str, value: &str| JsonLine {
            key: key.into(),
            value: value.into(),
        };
        let head = [line("time", r#""t""#), line("level", r#""info""#)];
        let named = [line("component", r#""c""#), line("msg", r#""hi""#)];
        let fields = [line("b", "false"), line("n", "2"), line("s", r#""x""#)];
        assert_eq!(
            json_lines(&record),
            [&head[..], &named[..], &fields[..]].concat()
        );
        assert_eq!(json_lines(&unnamed), [&head[..], &named[1..]].concat());
    }
}
