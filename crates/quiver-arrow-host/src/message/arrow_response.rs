use super::Headers;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrowResponse {
    pub status: u16,
    pub headers: Headers,
    pub body: Vec<u8>,
}

impl ArrowResponse {
    pub fn new(
        status: u16,
        body: Vec<u8>,
    ) -> Self {
        Self {
            status,
            headers: Headers::new(),
            body,
        }
    }

    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }
}
