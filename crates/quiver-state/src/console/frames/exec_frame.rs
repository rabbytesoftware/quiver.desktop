use serde_json::Value;

use super::unescaped::read_without_escapes;
use crate::console::entries::Stream;
use crate::console::escapes::without_escapes;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ExecFrame {
    Out { stream: Stream, data: String },
    Exit { code: i64, error: String },
    Error { status: u16, message: String },
    Raw(String),
}

pub fn parse_exec_frame(text: &str) -> ExecFrame {
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return ExecFrame::Raw(without_escapes(text));
    };
    let read = match value.get("type").and_then(Value::as_str) {
        Some("out") => out(&value),
        Some("exit") => exit(&value),
        Some("error") => Some(error(&value)),
        _ => None,
    };
    read.unwrap_or_else(|| ExecFrame::Raw(read_without_escapes(&value).to_string()))
}

fn said(
    frame: &Value,
    key: &str,
) -> Option<String> {
    frame.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn out(frame: &Value) -> Option<ExecFrame> {
    let stream = match said(frame, "stream").as_deref() {
        Some("stderr") => Stream::Stderr,
        _ => Stream::Stdout,
    };
    said(frame, "data").map(|data| ExecFrame::Out { stream, data })
}

fn exit(frame: &Value) -> Option<ExecFrame> {
    let code = frame.get("code").and_then(Value::as_i64)?;
    let error = without_escapes(&said(frame, "error").unwrap_or_default());
    Some(ExecFrame::Exit { code, error })
}

fn error(frame: &Value) -> ExecFrame {
    let status = frame.get("status").and_then(Value::as_u64);
    ExecFrame::Error {
        status: status
            .and_then(|status| u16::try_from(status).ok())
            .unwrap_or_default(),
        message: without_escapes(&said(frame, "message").unwrap_or_default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_frame_of_a_command_is_read_and_an_odd_one_is_shown_as_it_came() {
        let out = |stream, data: &str| ExecFrame::Out {
            stream,
            data: data.into(),
        };
        let exit = |code, error: &str| ExecFrame::Exit {
            code,
            error: error.into(),
        };
        let error = |status, message: &str| ExecFrame::Error {
            status,
            message: message.into(),
        };
        for (text, wanted) in [
            (
                r#"{"type":"out","stream":"stderr","data":"x\n"}"#,
                out(Stream::Stderr, "x\n"),
            ),
            (r#"{"type":"out","data":"y"}"#, out(Stream::Stdout, "y")),
            (r#"{"type":"exit","code":2}"#, exit(2, "")),
            (
                r#"{"type":"exit","code":2,"error":"usage"}"#,
                exit(2, "usage"),
            ),
            (
                r#"{"type":"error","status":403,"message":"no"}"#,
                error(403, "no"),
            ),
            (r#"{"type":"error"}"#, error(0, "")),
        ] {
            assert_eq!(parse_exec_frame(text), wanted, "{text}");
        }
        for text in [
            "junk",
            "[1]",
            r#"{"type":"out"}"#,
            r#"{"type":"exit"}"#,
            r#"{"type":"?"}"#,
        ] {
            assert_eq!(parse_exec_frame(text), ExecFrame::Raw(text.into()));
        }
    }

    #[test]
    fn an_odd_frame_keeps_no_escapes() {
        for (text, wanted) in [
            ("\u{1b}[31mjunk", "junk"),
            (r#"{"odd":"\u001b[31mred"}"#, r#"{"odd":"red"}"#),
        ] {
            assert_eq!(parse_exec_frame(text), ExecFrame::Raw(wanted.into()));
        }
    }

    #[test]
    fn the_reason_of_an_end_keeps_no_escapes() {
        for (text, wanted) in [
            (
                r#"{"type":"exit","code":1,"error":"\u001b[31mred"}"#,
                ExecFrame::Exit {
                    code: 1,
                    error: "red".into(),
                },
            ),
            (
                r#"{"type":"error","status":403,"message":"\u001b[31mred"}"#,
                ExecFrame::Error {
                    status: 403,
                    message: "red".into(),
                },
            ),
        ] {
            assert_eq!(parse_exec_frame(text), wanted);
        }
    }
}
