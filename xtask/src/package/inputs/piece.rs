use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub struct Piece {
    pub source: PathBuf,
    pub installed_as: String,
}
