//! The saved choice that views outside Settings also depend on: whether the build indicator is shown.

use quiver_state::console::build_info::{
    describe_desktop, BuildChannel, BuildIndicatorSetting, DesktopStamp,
};
use quiver_state::settings::preferences::load_build_indicator;

use super::AppModel;
use crate::services::AppServices;

/// The channel this desktop build was published on.
pub fn desktop_channel(services: &AppServices) -> BuildChannel {
    let info = services.release.build_info();
    describe_desktop(&DesktopStamp {
        channel: info.channel.clone(),
        label: info.stamp.label.clone(),
        commit: info.stamp.commit.clone(),
        built_at: info.stamp.built_at.and_then(|s| i64::try_from(s).ok()),
    })
    .channel
}

pub fn build_indicator(model: &AppModel) -> BuildIndicatorSetting {
    load_build_indicator(
        model.services.key_value.as_ref(),
        desktop_channel(&model.services),
    )
}
