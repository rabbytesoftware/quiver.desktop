use serde_json::{json, Value};

fn tool(
    name: &str,
    description: &str,
    props: Value,
    required: &[&str],
) -> Value {
    json!({ "name": name, "description": description,
            "inputSchema": { "type": "object", "properties": props, "required": required } })
}

pub fn tools() -> Vec<Value> {
    let id = json!({ "id": { "type": "string", "description": "stable element id from ui_tree" } });
    vec![
        tool(
            "app_launch",
            "Launch the app (built with --features e2e-bridge). env is an optional map.",
            json!({ "binary": { "type": "string" }, "env": { "type": "object" } }),
            &["binary"],
        ),
        tool("app_stop", "Kill the launched app.", json!({}), &[]),
        tool(
            "ui_tree",
            "Dump every element painted in the last frame (id, kind, label, bounds).",
            json!({}),
            &[],
        ),
        tool("ui_find", "Find one element by id.", id.clone(), &["id"]),
        tool("ui_click", "Click an element by id.", id.clone(), &["id"]),
        tool(
            "ui_type",
            "Type text, optionally into the element with this id.",
            json!({ "id": { "type": "string" }, "text": { "type": "string" } }),
            &["text"],
        ),
        tool(
            "ui_key",
            "Press a key chord, e.g. enter, cmd-k.",
            json!({ "keys": { "type": "string" } }),
            &["keys"],
        ),
        tool(
            "ui_scroll",
            "Scroll an element.",
            json!({ "id": { "type": "string" }, "dx": { "type": "number" }, "dy": { "type": "number" } }),
            &["id", "dy"],
        ),
        tool(
            "wait_signal",
            "Wait for a named app signal (never sleeps).",
            json!({ "signal": { "type": "string" }, "timeout_ms": { "type": "number" } }),
            &["signal"],
        ),
        tool(
            "wait_node",
            "Wait for an element to appear/disappear.",
            json!({ "id": { "type": "string" }, "present": { "type": "boolean" }, "timeout_ms": { "type": "number" } }),
            &["id"],
        ),
        tool("state_dump", "Dump the app state as JSON.", json!({}), &[]),
        tool(
            "logs",
            "Read the most recent app log lines.",
            json!({ "n": { "type": "number" } }),
            &[],
        ),
        tool(
            "screenshot",
            "Take a window screenshot (PNG).",
            json!({}),
            &[],
        ),
    ]
}
