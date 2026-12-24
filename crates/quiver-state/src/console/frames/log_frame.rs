use serde_json::{Map, Value};

use super::{LogField, LogLevel, LogRecord};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LogFrame {
    Log(LogRecord),
    Ready { seq: u64, reset: bool },
    Raw(String),
}

pub fn parse_log_frame(data: &str) -> LogFrame {
    let Ok(Value::Object(frame)) = serde_json::from_str::<Value>(data) else {
        return LogFrame::Raw(data.to_owned());
    };
    let read = match frame.get("type").and_then(Value::as_str) {
        Some("log") => log(&frame),
        Some("ready") => ready(&frame),
        _ => None,
    };
    read.unwrap_or_else(|| LogFrame::Raw(data.to_owned()))
}

fn ready(frame: &Map<String, Value>) -> Option<LogFrame> {
    Some(LogFrame::Ready {
        seq: whole_number(frame.get("seq")?)?,
        reset: frame.get("reset") == Some(&Value::Bool(true)),
    })
}

fn log(frame: &Map<String, Value>) -> Option<LogFrame> {
    let text = |key: &str| frame.get(key).and_then(Value::as_str).map(str::to_owned);
    let fields = frame.get("fields").and_then(Value::as_object);
    Some(LogFrame::Log(LogRecord {
        seq: whole_number(frame.get("seq")?)?,
        iso: text("time").unwrap_or_default(),
        level: LogLevel::read(frame.get("level")),
        component: text("component").unwrap_or_default(),
        msg: text("msg")?,
        fields: fields.map(fields_of).unwrap_or_default(),
    }))
}

fn fields_of(fields: &Map<String, Value>) -> Vec<LogField> {
    let field = |(key, value): (&String, &Value)| LogField {
        key: key.clone(),
        value: value.clone(),
    };
    fields.iter().map(field).collect()
}

fn whole_number(value: &Value) -> Option<u64> {
    let written_as_float = || value.as_f64().filter(|number| is_whole(*number));
    value
        .as_u64()
        .or_else(|| written_as_float().map(|number| number as u64))
}

fn is_whole(number: f64) -> bool {
    number >= 0.0 && number.fract() == 0.0
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_log_frame_keeps_everything_the_core_said() {
        let full = json!({
            "type": "log", "seq": 412, "time": "2026-10-04T14:02:14.390123Z", "level": "warn",
            "component": "release", "msg": "channel lookup slow",
            "fields": {"ns": "github.com/char2cs/crowbar", "retry": 1},
        });
        let bare = json!({"type": "log", "seq": 7.0, "msg": "m"});
        let field = |key: &str, value| LogField {
            key: key.into(),
            value,
        };
        for (frame, wanted) in [
            (
                full,
                LogRecord {
                    seq: 412,
                    iso: "2026-10-04T14:02:14.390123Z".into(),
                    level: LogLevel::Warn,
                    component: "release".into(),
                    msg: "channel lookup slow".into(),
                    fields: vec![
                        field("ns", json!("github.com/char2cs/crowbar")),
                        field("retry", json!(1)),
                    ],
                },
            ),
            (
                bare,
                LogRecord {
                    seq: 7,
                    iso: String::new(),
                    level: LogLevel::Info,
                    component: String::new(),
                    msg: "m".into(),
                    fields: Vec::new(),
                },
            ),
        ] {
            assert_eq!(parse_log_frame(&frame.to_string()), LogFrame::Log(wanted));
        }
    }

    #[test]
    fn the_end_of_a_replay_says_whether_the_core_started_again() {
        for (frame, reset) in [
            (r#"{"type":"ready","seq":3,"reset":true}"#, true),
            (r#"{"type":"ready","seq":3}"#, false),
            (r#"{"type":"ready","seq":3,"reset":"yes"}"#, false),
        ] {
            assert_eq!(
                parse_log_frame(frame),
                LogFrame::Ready { seq: 3, reset },
                "{frame}"
            );
        }
    }

    #[test]
    fn what_cannot_be_read_is_shown_as_it_came() {
        for text in [
            "not json",
            "[1,2]",
            "42",
            r#"{"type":"ready"}"#,
            r#"{"type":"log","seq":1}"#,
            r#"{"type":"log","msg":"x"}"#,
            r#"{"type":"log","seq":-1,"msg":"x"}"#,
            r#"{"type":"gap"}"#,
            r#"{"nope":1}"#,
        ] {
            assert_eq!(parse_log_frame(text), LogFrame::Raw(text.into()), "{text}");
        }
    }
}
