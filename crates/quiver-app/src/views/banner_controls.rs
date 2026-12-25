use gpui::prelude::*;
use gpui::{Hsla, SharedString};
use quiver_state::arrow_details::banner::Action;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    tooltip, BannerRole, Button, ButtonSize, ButtonTone, Icon, IconButton, IconButtonLook, IconName,
};

const ICON: f32 = 18.0;

#[derive(Clone, Copy)]
pub struct BannerControls {
    pub ink: Hsla,
    pub height: f32,
}

impl BannerControls {
    pub fn icon(name: IconName) -> Icon {
        Icon::new(name).size(ICON)
    }

    pub fn labelled(
        self,
        id: impl Into<SharedString>,
        role: BannerRole,
        icon: Option<IconName>,
        label: String,
    ) -> Button {
        let id: SharedString = id.into();
        Button::new(id.clone())
            .tone(ButtonTone::Banner(role, self.ink))
            .size(ButtonSize::Large)
            .height(self.height)
            .children(icon.map(Self::icon))
            .label(label.clone())
            .child(probe(id, Kind::Button, label, true, ""))
    }

    pub fn icon_only(
        self,
        id: impl Into<SharedString>,
        icon: IconName,
        label: String,
    ) -> IconButton {
        let id: SharedString = id.into();
        IconButton::new(id.clone(), icon)
            .look(IconButtonLook::Banner(BannerRole::Other, self.ink))
            .height(self.height)
            .tooltip(tooltip(label.clone()))
            .child(probe(id, Kind::Button, label, true, ""))
    }
}

pub fn action_icon(action: &Action) -> Option<IconName> {
    match action {
        Action::Install | Action::Reinstall => Some(IconName::DownloadSimple),
        Action::Update | Action::Switch { .. } => Some(IconName::Update),
        Action::Restart => Some(IconName::ArrowClockwise),
        Action::Start => Some(IconName::PlayBold),
        Action::Stop => Some(IconName::StopSmall),
        Action::AddToLibrary => Some(IconName::Plus),
        Action::Run(_) => None,
    }
}
