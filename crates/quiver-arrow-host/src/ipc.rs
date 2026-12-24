use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};

use crate::message::Headers;
use crate::Result;

mod base64_bytes {
    use super::{Engine, STANDARD};
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(
        bytes: &[u8],
        s: S,
    ) -> Result<S::Ok, S::Error> {
        s.serialize_str(&STANDARD.encode(bytes))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        let text = String::deserialize(d)?;
        STANDARD.decode(text).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolRequest {
    pub id: u64,
    pub method: String,
    pub uri: String,
    pub headers: Headers,
    #[serde(with = "base64_bytes")]
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolResponse {
    pub id: u64,
    pub status: u16,
    pub headers: Headers,
    #[serde(with = "base64_bytes")]
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PageBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HostToWindow {
    Navigate { url: String },
    Reload,
    Close,
    Title { title: String },
    Bounds(PageBounds),
    Visible { visible: bool },
    Focus,
    ProtocolResponse(ProtocolResponse),
    Deliver { json: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WindowToHost {
    Ready,
    Closed,
    Failed,
    ProtocolRequest(ProtocolRequest),
    Shim { json: String },
}

pub fn encode_line<T: Serialize>(msg: &T) -> Result<String> {
    Ok(serde_json::to_string(msg)?)
}

pub fn decode_line<'a, T: Deserialize<'a>>(line: &'a str) -> Result<T> {
    Ok(serde_json::from_str(line.trim_end())?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> ProtocolRequest {
        ProtocolRequest {
            id: 7,
            method: "POST".into(),
            uri: "arrow-app://abc.localhost/api?x=1".into(),
            headers: [("content-type", "application/json")].into_iter().collect(),
            body: vec![0, 159, 255, b'\n'],
        }
    }

    #[test]
    fn host_to_window_round_trips() {
        let msgs = [
            HostToWindow::Navigate {
                url: "arrow-app://abc.localhost/".into(),
            },
            HostToWindow::Reload,
            HostToWindow::Close,
            HostToWindow::Title {
                title: "Chat".into(),
            },
            HostToWindow::Bounds(PageBounds {
                x: 240.0,
                y: 56.5,
                width: 960.0,
                height: 744.0,
            }),
            HostToWindow::Visible { visible: false },
            HostToWindow::Focus,
            HostToWindow::Deliver {
                json: r#"{"type":"ws-open","id":"a"}"#.into(),
            },
            HostToWindow::ProtocolResponse(ProtocolResponse {
                id: 7,
                status: 200,
                headers: Headers::new(),
                body: b"\xff\x00".to_vec(),
            }),
        ];
        for msg in msgs {
            let line = encode_line(&msg).unwrap();
            assert!(!line.contains('\n'), "{line}");
            assert_eq!(decode_line::<HostToWindow>(&line).unwrap(), msg);
        }
    }

    #[test]
    fn window_to_host_round_trips_with_binary_bodies_on_one_line() {
        for msg in [
            WindowToHost::Ready,
            WindowToHost::Closed,
            WindowToHost::Failed,
            WindowToHost::Shim {
                json: r#"{"type":"hello"}"#.into(),
            },
            WindowToHost::ProtocolRequest(request()),
        ] {
            let line = encode_line(&msg).unwrap();
            assert!(!line.contains('\n'), "{line}");
            assert_eq!(
                decode_line::<WindowToHost>(&format!("{line}\n")).unwrap(),
                msg
            );
        }
    }

    #[test]
    fn wire_format_is_tagged_snake_case() {
        assert_eq!(
            encode_line(&WindowToHost::Ready).unwrap(),
            r#"{"type":"ready"}"#
        );
        assert_eq!(
            encode_line(&HostToWindow::Reload).unwrap(),
            r#"{"type":"reload"}"#
        );
        let line = encode_line(&WindowToHost::ProtocolRequest(request())).unwrap();
        assert!(
            line.starts_with(r#"{"type":"protocol_request","id":7"#),
            "{line}"
        );
    }

    #[test]
    fn garbage_is_an_error_not_a_panic() {
        assert!(decode_line::<WindowToHost>("not json").is_err());
        assert!(decode_line::<WindowToHost>(r#"{"type":"nope"}"#).is_err());
        assert!(decode_line::<WindowToHost>(
			r#"{"type":"protocol_request","id":1,"method":"GET","uri":"x","headers":[],"body":"!!"}"#
		)
		.is_err());
    }
}
