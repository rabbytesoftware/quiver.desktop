use std::time::Duration;

use ::http::Request;

use super::check_line;
use super::splitter::NdjsonSplitter;
use crate::console::FrameSink;
use crate::transport::Transport;

const EXEC_PATH: &str = "/v0/console/exec";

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
        Ok(r) => r,
        Err(e) => return sink.send(error_frame(0, &e.to_string())),
    };

    if response.status != 200 {
        let mut body = Vec::new();
        while let Some(Ok(chunk)) = response.chunks.recv().await {
            body.extend_from_slice(&chunk);
            if body.len() > MAX_ERROR_BODY_BYTES {
                break;
            }
        }
        return sink.send(error_frame(
            response.status,
            &error_message(response.status, &body),
        ));
    }

    let mut splitter = NdjsonSplitter::new();
    let mut exited = false;
    let mut failure: Option<String> = None;
    while let Some(chunk) = response.chunks.recv().await {
        match chunk {
            Ok(bytes) => {
                for frame in splitter.push(&bytes) {
                    exited |= is_exit_frame(&frame);
                    sink.send(frame);
                }
            }
            Err(e) => {
                failure = Some(e.to_string());
                break;
            }
        }
    }
    if let Some(last) = splitter.finish() {
        exited |= is_exit_frame(&last);
        sink.send(last);
    }
    if !exited {
        let why = match failure {
            Some(why) => why,
            None => "the connection ended before the command finished".into(),
        };
        sink.send(error_frame(0, &why));
    }
}
