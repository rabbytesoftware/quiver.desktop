use super::{Edges, Frame};

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Space {
    pub work_area: Option<Frame>,
    pub around: Edges,
}
