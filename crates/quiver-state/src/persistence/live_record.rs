use serde_json::Value;

use super::schemas::ArrowCatalogRecord;
use crate::domain::{
    parse_arrow_origin, parse_inference_confidence, ArrowOrigin, InferenceConfidence,
};

const CONFIDENCE: &str = "/inference/confidence";

pub(super) fn text(
    frame: &Value,
    key: &str,
) -> Option<String> {
    frame.get(key).and_then(Value::as_str).map(str::to_string)
}

fn media(
    frame: &Value,
    key: &str,
) -> Option<String> {
    frame
        .pointer(&format!("/media/{key}"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| text(frame, key))
        .filter(|url| !url.is_empty())
}

fn tags(frame: &Value) -> Vec<String> {
    let Some(tags) = frame.get("tags").and_then(Value::as_array) else {
        return Vec::new();
    };
    tags.iter()
        .filter_map(|tag| tag.as_str().map(str::to_string))
        .collect()
}

fn origin(
    frame: &Value,
    known: &ArrowCatalogRecord,
) -> ArrowOrigin {
    match text(frame, "origin").filter(|wire| !wire.is_empty()) {
        Some(wire) => parse_arrow_origin(Some(&wire)),
        None => known.origin.unwrap_or(ArrowOrigin::Declared),
    }
}

fn confidence(
    frame: &Value,
    origin: ArrowOrigin,
    known: &ArrowCatalogRecord,
) -> Option<InferenceConfidence> {
    if origin == ArrowOrigin::Declared {
        return None;
    }
    match frame.pointer(CONFIDENCE).and_then(Value::as_str) {
        Some(wire) => parse_inference_confidence(Some(wire)),
        None => known.confidence,
    }
}

pub(super) fn live_record(
    frame: &Value,
    namespace: &str,
    known: ArrowCatalogRecord,
) -> ArrowCatalogRecord {
    let origin = origin(frame, &known);
    ArrowCatalogRecord {
        namespace: namespace.to_string(),
        name: text(frame, "name").unwrap_or_default(),
        description: text(frame, "description").unwrap_or_default(),
        tags: tags(frame),
        icon: media(frame, "icon"),
        banner: media(frame, "banner"),
        version: text(frame, "version").unwrap_or(known.version.clone()),
        last_used_at: text(frame, "last_used_at").or(known.last_used_at.clone()),
        origin: Some(origin),
        confidence: confidence(frame, origin, &known),
        stars: frame.get("stars").and_then(Value::as_u64).or(known.stars),
        startable: frame
            .get("startable")
            .and_then(Value::as_bool)
            .or(known.startable),
        ..known
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::domain::Extends;

    const UPSERTED: &str = include_str!("../../tests/fixtures/contract/arrow_upserted.json");

    fn known() -> ArrowCatalogRecord {
        ArrowCatalogRecord {
            connection_id: "local".into(),
            namespace: "github.com/char2cs/crowbar@stable".into(),
            name: "Old".into(),
            version: "v1.4.0".into(),
            extends: Some(Extends {
                namespace: "p".into(),
                extension_type: "theme".into(),
            }),
            parent: Some("p@stable".into()),
            compatible_os: vec!["linux/amd64".into()],
            stars: Some(7),
            ..ArrowCatalogRecord::default()
        }
    }

    #[test]
    fn a_message_without_an_origin_takes_no_mark_from_an_auto_made_arrow() {
        let inferred = ArrowCatalogRecord {
            origin: Some(ArrowOrigin::Inferred),
            confidence: Some(InferenceConfidence::Low),
            host_confidence: Some(InferenceConfidence::High),
            ..known()
        };
        for origin in [json!(null), json!("")] {
            let frame = json!({"namespace": inferred.namespace, "name": "Old", "origin": origin});
            let read = live_record(&frame, &inferred.namespace, inferred.clone());
            assert_eq!(
                (read.origin, read.confidence, read.host_confidence),
                (
                    inferred.origin,
                    inferred.confidence,
                    inferred.host_confidence
                )
            );
        }
    }

    #[test]
    fn a_message_replaces_what_it_carries_and_keeps_the_rest() {
        let frame = serde_json::from_str(UPSERTED).unwrap();
        let namespace = "github.com/char2cs/crowbar@nightly";
        assert_eq!(
            live_record(&frame, namespace, known()),
            ArrowCatalogRecord {
                namespace: namespace.into(),
                name: "Crowbar".into(),
                description: "Many coding agents, one window".into(),
                tags: vec!["developer-tools".into()],
                icon: Some("https://example.com/crowbar.png".into()),
                banner: None,
                last_used_at: Some("2026-12-23T08:00:00Z".into()),
                origin: Some(ArrowOrigin::Declared),
                stars: Some(1240),
                startable: Some(true),
                ..known()
            }
        );
    }

    #[test]
    fn whether_it_can_start_follows_the_message_that_says_it() {
        let known = ArrowCatalogRecord {
            startable: Some(false),
            ..known()
        };
        for (frame, expected) in [
            (json!({"name": "Old", "startable": true}), Some(true)),
            (json!({"name": "Old"}), Some(false)),
        ] {
            let record = live_record(&frame, "a@1", known.clone());
            assert_eq!(record.startable, expected);
        }
    }

    #[test]
    fn stars_a_message_leaves_out_stay_as_they_were() {
        let record = live_record(&json!({"name": "Old"}), "a@1", known());
        assert_eq!(record.stars, Some(7));
        let unknown = live_record(
            &json!({"name": "New"}),
            "a@1",
            ArrowCatalogRecord::default(),
        );
        assert_eq!(unknown.stars, None);
    }
}
