use super::{Extends, PlatformMark};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TileCorner {
    Extension(Extends),
    Platforms(Vec<PlatformMark>),
}
