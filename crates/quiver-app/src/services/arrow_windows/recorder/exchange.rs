#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exchange {
    pub namespace: String,
    pub method: String,
    pub path: String,
    pub status: u16,
    pub csp: Option<String>,
    pub content_type: Option<String>,
    pub request_headers: Vec<String>,
}
