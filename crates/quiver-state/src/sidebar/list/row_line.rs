#[derive(Clone, Debug, PartialEq)]
pub enum RowLine {
    Address(String),
    Words(String),
    Share { fraction: f32, percent: String },
}
