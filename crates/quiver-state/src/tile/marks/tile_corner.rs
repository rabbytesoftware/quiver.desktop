use super::PlatformMark;
use crate::domain::Extends;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TileCorner {
    Extension(Extends),
    Platforms(Vec<PlatformMark>),
}
