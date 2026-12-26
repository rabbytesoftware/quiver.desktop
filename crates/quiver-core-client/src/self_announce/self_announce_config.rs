#[derive(Debug, Clone, Default)]
pub struct SelfAnnounceConfig {
    pub build_tag: Option<String>,
    pub build_channel: String,
}
