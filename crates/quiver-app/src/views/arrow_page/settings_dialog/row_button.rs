use gpui::prelude::*;
use gpui::SharedString;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{Button, ButtonSize, Icon, IconName};

const ACTION_WIDTH: f32 = 112.0;
const FIELD_ACTION_WIDTH: f32 = 64.0;
const ARROW_ACTION_WIDTH: f32 = 88.0;
const ICON: f32 = 16.0;

#[derive(Clone, Copy)]
pub enum RowButton {
    Action,
    BesideAField,
    OfAnArrow,
    NextStep,
}

impl RowButton {
    pub fn drawn(
        self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: Option<IconName>,
    ) -> Button {
        let (id, label) = (id.into(), label.into());
        let (size, width) = match self {
            Self::Action => (ButtonSize::Row, Some(ACTION_WIDTH)),
            Self::BesideAField => (ButtonSize::Row, Some(FIELD_ACTION_WIDTH)),
            Self::OfAnArrow => (ButtonSize::Small, Some(ARROW_ACTION_WIDTH)),
            Self::NextStep => (ButtonSize::Small, None),
        };
        let button = Button::new(id.clone()).size(size);
        let button = match width {
            Some(width) => button.width(width),
            None => button,
        };
        button
            .children(icon.map(|icon| Icon::new(icon).size(ICON)))
            .label(label.clone())
            .child(probe(id, Kind::Button, label, true, ""))
    }
}
