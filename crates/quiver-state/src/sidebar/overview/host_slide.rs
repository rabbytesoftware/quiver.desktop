#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HostSlide {
    pub from: usize,
    pub to: usize,
    pub progress: f64,
}
