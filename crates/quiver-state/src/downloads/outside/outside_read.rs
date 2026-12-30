use super::OutsideArrow;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutsideRead {
    UnderWay,
    Unanswered,
    Answered(Box<OutsideArrow>),
}
