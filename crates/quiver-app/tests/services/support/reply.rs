pub enum Reply {
    Json(u16, String),
    Stall,
    WebSocket(Vec<String>),
}
