use super::{ExtensionOf, PlatformMark};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TileCorner {
    Extension(ExtensionOf),
    Platforms(Vec<PlatformMark>),
}
