use super::DrawnArt;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TileArt {
    Banner { url: String, drawn: DrawnArt },
    Drawn(DrawnArt),
}
