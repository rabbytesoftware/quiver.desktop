use crate::arrow_details::platform::{os_label, platform_name};
use crate::domain::ArrowDetail;
use crate::i18n::en::arrow_page::inspect as keys;
use crate::i18n::{Params, Translator};
use crate::tile::PlatformFamily;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformChoice {
    pub platform: String,
    pub label: String,
}

const SHOWN_FIRST: [PlatformFamily; 3] = [
    PlatformFamily::MacOs,
    PlatformFamily::Linux,
    PlatformFamily::Windows,
];

fn place(platform: &str) -> usize {
    SHOWN_FIRST
        .iter()
        .position(|family| family.builds(platform))
        .unwrap_or(SHOWN_FIRST.len())
}

impl PlatformChoice {
    fn new(
        platform: &str,
        host_platform: &str,
        tr: &Translator,
    ) -> Self {
        let name = platform_name(platform);
        let label = match platform == host_platform {
            true => tr.t_with(
                keys::THIS_ONE,
                &Params::new()
                    .with("platform", name)
                    .with("machine", os_label(platform)),
            ),
            false => name,
        };
        Self {
            platform: platform.into(),
            label,
        }
    }

    pub(super) fn all_of(
        detail: &ArrowDetail,
        host_platform: &str,
        tr: &Translator,
    ) -> Vec<Self> {
        let mut platforms: Vec<&str> = detail
            .targets
            .iter()
            .map(|target| target.platform.as_str())
            .collect();
        platforms.sort_by_key(|platform| (place(platform), *platform));
        platforms
            .into_iter()
            .map(|platform| Self::new(platform, host_platform, tr))
            .collect()
    }
}
