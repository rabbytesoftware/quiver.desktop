use super::{Frame, Space};

#[derive(Debug, Clone, PartialEq)]
pub struct Screen {
    pub name: String,
    pub whole: Frame,
    pub space: Space,
}

impl Screen {
    pub(super) fn room(&self) -> Frame {
        let around = self.space.around;
        let work_area = self.space.work_area.filter(Frame::is_usable);
        let work_area = work_area
            .map(|area| area.shared_with(&self.whole))
            .filter(Frame::is_usable)
            .unwrap_or(self.whole);
        Frame {
            x: work_area.x + around.left,
            y: work_area.y + around.top,
            width: work_area.width - around.left - around.right,
            height: work_area.height - around.top - around.bottom,
        }
    }
}
