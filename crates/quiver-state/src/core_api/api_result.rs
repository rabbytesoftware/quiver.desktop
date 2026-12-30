#[derive(Debug, Clone, PartialEq)]
pub struct ApiResult<T> {
    pub status: u16,
    pub data: T,
}
