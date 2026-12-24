use gpui::SharedString;

use crate::pictures::icon_name::IconName;

pub struct ModeTab {
    pub(crate) label: SharedString,
    pub(crate) icon: IconName,
    pub(crate) selected_icon: IconName,
    pub(crate) progress: Option<f32>,
    pub(crate) probe: SharedString,
}

impl ModeTab {
    pub fn new(
        probe: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: IconName,
        selected_icon: IconName,
    ) -> Self {
        Self {
            label: label.into(),
            icon,
            selected_icon,
            progress: None,
            probe: probe.into(),
        }
    }

    pub fn progress(
        mut self,
        fraction: Option<f32>,
    ) -> Self {
        self.progress = fraction;
        self
    }
}
