mod build_channel;
mod build_descriptor;
mod build_indicator_setting;
mod desktop_stamp;
mod release_version;

pub use build_channel::BuildChannel;
pub use build_descriptor::BuildDescriptor;
pub use build_indicator_setting::{BuildIndicatorSetting, BUILD_INDICATOR_STORAGE_KEY};
pub use desktop_stamp::DesktopStamp;
