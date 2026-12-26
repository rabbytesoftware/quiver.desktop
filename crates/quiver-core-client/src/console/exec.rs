use std::time::Duration;

use ::http::Request;

use super::check_line;
use super::splitter::NdjsonSplitter;
use crate::console::FrameSink;
use crate::transport::{StreamResponse, Transport};

const EXEC_PATH: &str = "/v0/console/exec";
const ENDED_EARLY: &str = "the connection ended before the command finished";
const OK: u16 = 200;

pub(super) const MAX_ERROR_BODY_BYTES: usize = 64 * 1024;

pub(super) fn error_frame(
    status: u16,
    message: &str,
) -> String {
    serde_json::json!({"type": "error", "status": status, "message": message}).to_string()
}

fn error_message(
    status: u16,
    body: &[u8],
) -> String {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(str::to_owned))
        .filter(|m| !m.is_empty())
        .unwrap_or_else(|| format!("the daemon answered {status}"))
}

fn is_exit_frame(line: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(line)
        .ok()
        .and_then(|v| v.get("type").and_then(|t| t.as_str()).map(|t| t == "exit"))
        .unwrap_or(false)
}

fn exec_request(line: &str) -> Request<Vec<u8>> {
    let body = serde_json::to_vec(&serde_json::json!({ "line": line })).unwrap_or_default();
    Request::builder()
        .method("POST")
        .uri(format!("quiver://localhost{EXEC_PATH}"))
        .header("content-type", "application/json")
        .header("accept", "application/x-ndjson")
        .body(body)
        .unwrap_or_else(|_| Request::new(Vec::new()))
}

pub async fn run_exec<S: FrameSink>(
    transport: &dyn Transport,
    line: &str,
    sink: &S,
    deadline: Duration,
) {
    if let Err(err) = check_line(line) {
        return sink.send(error_frame(0, &err.to_string()));
    }
    let request = exec_request(line);
    let mut response = match transport.request_stream(request, deadline).await {
        Ok(response) => response,
        Err(error) => return sink.send(error_frame(0, &error.to_string())),
    };
    if response.status != OK {
        return sink.send(refusal(response).await);
    }

    let mut has_exited = false;
    let mut hand_on = |frame: String| {
        has_exited |= is_exit_frame(&frame);
        sink.send(frame);
    };
    let mut splitter = NdjsonSplitter::new();
    let mut why = ENDED_EARLY.to_owned();
    while let Some(chunk) = response.chunks.recv().await {
        let Ok(bytes) = chunk.map_err(|error| why = error.to_string()) else {
            break;
        };
        splitter.push(&bytes).into_iter().for_each(&mut hand_on);
    }
    splitter.finish().into_iter().for_each(&mut hand_on);
    if !has_exited {
        sink.send(error_frame(0, &why));
    }
}

async fn refusal(mut response: StreamResponse) -> String {
    let mut body = Vec::new();
    while body.len() <= MAX_ERROR_BODY_BYTES {
        let Some(Ok(chunk)) = response.chunks.recv().await else {
            break;
        };
        body.extend_from_slice(&chunk);
    }
    error_frame(response.status, &error_message(response.status, &body))
}
