use quiver_state::console::build_info::{BuildDescriptor, BuildIndicatorSetting, DesktopStamp};
use quiver_state::settings::preferences::load_build_indicator;

use super::AppModel;
use crate::services::AppServices;

const SECOND_MS: i64 = 1000;

pub fn desktop_build(services: &AppServices) -> BuildDescriptor {
    let info = services.release.build_info();
    let built_at = info
        .stamp
        .built_at
        .and_then(|seconds| i64::try_from(seconds).ok());
    BuildDescriptor::from(DesktopStamp {
        channel: info.channel.clone(),
        label: info.stamp.label.clone(),
        built_at_ms: built_at.map(|seconds| seconds * SECOND_MS),
    })
}

pub fn build_indicator(model: &AppModel) -> BuildIndicatorSetting {
    let channel = desktop_build(&model.services).channel;
    load_build_indicator(model.services.key_value.as_ref(), channel)
}
