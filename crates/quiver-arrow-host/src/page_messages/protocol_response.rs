use crate::message::Headers;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtocolResponse {
    pub id: u64,
    pub status: u16,
    pub headers: Headers,
    pub body: Vec<u8>,
}
