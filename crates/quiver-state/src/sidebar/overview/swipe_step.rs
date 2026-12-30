use super::HostSlide;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SwipeStep {
    Rest,
    Follow(HostSlide),
    GoTo(HostSlide),
    SpringBack,
}
