use quiver_state::console::{parse_log_frame, LogFrame, NewEntry, Note, Stream, Tone};
use serde_json::{json, Value};

const COMMAND_AT: i64 = 1_791_711_005_000;

pub fn console_entries() -> Vec<NewEntry> {
    let log = log_frames().into_iter().filter_map(|frame| record(&frame));
    log.chain(answered_command()).collect()
}

fn record(frame: &Value) -> Option<NewEntry> {
    match parse_log_frame(frame) {
        LogFrame::Log(record) => Some(NewEntry::Log(record)),
        LogFrame::Ready { .. } | LogFrame::Raw(_) => None,
    }
}

fn log_frames() -> Vec<Value> {
    vec![
        json!({
            "type": "log", "seq": 1, "time": "2026-10-11T09:30:01.204Z", "level": "info",
            "component": "daemon", "msg": "daemon listening",
            "fields": {"addr": "~/.quiver/quiver.sock", "pid": 48213}
        }),
        json!({
            "type": "log", "seq": 2, "time": "2026-10-11T09:30:01.531Z", "level": "info",
            "component": "catalog", "msg": "catalog loaded",
            "fields": {"arrows": 5, "took": "38ms"}
        }),
        json!({
            "type": "log", "seq": 3, "time": "2026-10-11T09:30:01.802Z", "level": "debug",
            "component": "topic", "msg": "subscribed",
            "fields": {"topic": "quiver-arrow", "peers": 2}
        }),
        json!({
            "type": "log", "seq": 4, "time": "2026-10-11T09:30:02.116Z", "level": "info",
            "msg": "registered github.com/rabbytesoftware/quiver.desktop",
            "fields": {"ref": "nightly-rolling", "auto": true}
        }),
        json!({
            "type": "log", "seq": 5, "time": "2026-10-11T09:30:03.470Z", "level": "warn",
            "component": "release", "msg": "channel lookup slow",
            "fields": {"ns": "github.com/char2cs/crowbar", "took": "1.8s", "retry": 1}
        }),
        json!({
            "type": "log", "seq": 6, "time": "2026-10-11T09:30:04.009Z", "level": "info",
            "component": "arrow", "msg": "update available",
            "fields": {"ns": "github.com/example/tidepool", "from": "v1.1.4", "to": "v1.2.0"}
        }),
        json!({
            "type": "log", "seq": 7, "time": "2026-10-11T09:30:04.388Z", "level": "error",
            "component": "release", "msg": "checksum mismatch",
            "fields": {
                "ns": "github.com/example/wavelength",
                "want": "sha256:9f2c4d0b7a61e85f3c9d2ab0474e6f18d35c7be9a0f1428663d7c5b1ea9402e1",
                "got": "sha256:41ab93e07c5d2f8816ba4e0fd97c3625b8a1f4de60c97b352e8d1f0a64bc5307",
                "err": "asset rejected"
            }
        }),
        json!({
            "type": "log", "seq": 8, "time": "2026-10-11T09:30:04.391Z", "level": "info",
            "component": "arrow", "msg": "install rolled back",
            "fields": {"ns": "github.com/example/wavelength", "took": "3ms"}
        }),
    ]
}

fn answered_command() -> [NewEntry; 4] {
    let out = |text: &str| NewEntry::Out {
        stream: Stream::Stdout,
        text: text.into(),
    };
    [
        NewEntry::Cmd {
            text: "arrow list".into(),
            at: COMMAND_AT,
        },
        out("github.com/rabbyte/grafana   running   v11.4.0"),
        out("github.com/rabbyte/caddy     stopped   v2.8.4"),
        NewEntry::Note {
            tone: Tone::Info,
            note: Note::Text("2 arrows".into()),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_of_the_demo_s_log_is_one_the_console_reads() {
        let read = |frame: Value| match parse_log_frame(&frame) {
            LogFrame::Log(record) => NewEntry::Log(record),
            odd => panic!("{odd:?}"),
        };
        let mut wanted: Vec<NewEntry> = log_frames().into_iter().map(read).collect();
        wanted.extend(answered_command());
        assert_eq!(console_entries(), wanted);
    }
}
