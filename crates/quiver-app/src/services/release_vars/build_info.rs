use quiver_release::build_info::{build_stamp, release_tag, BuildStamp};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildInfo {
    pub tag: Option<String>,
    pub stamp: BuildStamp,
    pub channel: String,
}

impl BuildInfo {
    pub fn baked() -> Self {
        let stamp = build_stamp();
        let channel = option_env!("QUIVER_DESKTOP_BUILD_CHANNEL")
            .map(str::to_owned)
            .or_else(|| {
                let label = stamp.label.as_deref()?;
                Some(label.split_once('-')?.0.to_owned())
            })
            .unwrap_or_default();
        Self {
            tag: release_tag().map(str::to_owned),
            stamp,
            channel,
        }
    }
}
