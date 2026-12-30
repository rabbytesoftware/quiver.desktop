mod answers;
mod arguments;
mod session;
mod tools;

use anyhow::Result;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

use session::Session;

const PROTOCOL_VERSION: &str = "2024-11-05";

#[tokio::main]
async fn main() -> Result<()> {
    let mut session = Session::default();
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    let mut out = tokio::io::stdout();
    while let Some(line) = lines.next_line().await? {
        let Some(answer) = answer_to(&mut session, &line).await else {
            continue;
        };
        out.write_all(format!("{answer}\n").as_bytes()).await?;
        out.flush().await?;
    }
    Ok(())
}

async fn answer_to(
    session: &mut Session,
    line: &str,
) -> Option<Value> {
    let request: Value = serde_json::from_str(line).ok()?;
    let result = match request["method"].as_str()? {
        "initialize" => introduction(),
        "tools/list" => json!({ "tools": tools::tools() }),
        "tools/call" => session.call(&request["params"]).await,
        _ => return None,
    };
    let id = request.get("id")?;
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

fn introduction() -> Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": "quiver-mcp", "version": env!("CARGO_PKG_VERSION") }
    })
}
