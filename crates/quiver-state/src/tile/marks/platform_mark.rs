use super::PlatformFamily;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlatformMark {
    pub family: PlatformFamily,
    pub is_host: bool,
}

impl PlatformMark {
    pub fn all_of(
        compatible_os: &[String],
        host_platform: Option<&str>,
    ) -> Vec<Self> {
        PlatformFamily::ALL
            .into_iter()
            .filter(|family| compatible_os.iter().any(|os| family.builds(os)))
            .map(|family| Self {
                family,
                is_host: host_platform.is_some_and(|platform| family.builds(platform)),
            })
            .collect()
    }
}
