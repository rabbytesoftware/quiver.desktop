#[derive(Clone, Debug)]
pub struct Question {
    pub title: String,
    pub message: String,
    pub cancel: String,
    pub go: String,
    pub is_destructive: bool,
}
