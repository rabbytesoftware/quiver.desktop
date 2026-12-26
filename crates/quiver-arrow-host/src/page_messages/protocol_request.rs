use crate::message::Headers;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtocolRequest {
    pub id: u64,
    pub method: String,
    pub uri: String,
    pub headers: Headers,
    pub body: Vec<u8>,
}
