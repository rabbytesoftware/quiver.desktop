use super::Headers;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrowRequest {
    pub method: String,
    pub uri: String,
    pub headers: Headers,
    pub body: Vec<u8>,
}

impl ArrowRequest {
    pub fn get(uri: impl Into<String>) -> Self {
        Self {
            method: "GET".into(),
            uri: uri.into(),
            headers: Headers::new(),
            body: Vec::new(),
        }
    }
}
