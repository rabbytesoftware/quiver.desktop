use super::QuiverPart;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NothingNew {
    InQuiver,
    InPart(QuiverPart),
}
