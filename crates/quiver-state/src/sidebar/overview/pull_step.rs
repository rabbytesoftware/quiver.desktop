#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PullStep {
    Rest,
    Dip(f64),
    Open,
    Close,
}
