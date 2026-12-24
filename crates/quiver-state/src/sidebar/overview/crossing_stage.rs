#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CrossingStage {
    Held(f64),
    Going,
    Returning,
}
