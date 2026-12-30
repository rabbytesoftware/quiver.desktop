use serde::{Deserialize, Serialize};

use super::{ArrowLifecycle, ArrowMethod, ArrowRequirement, Exposes};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ArrowTarget {
    pub platform: String,
    pub requirement: ArrowRequirement,
    pub lifecycle: ArrowLifecycle,
    pub methods: Vec<ArrowMethod>,
    pub exposes: Exposes,
}

pub fn target_for_platform<'a>(
    targets: &'a [ArrowTarget],
    platform: &str,
) -> Option<&'a ArrowTarget> {
    targets
        .iter()
        .find(|target| target.platform == platform)
        .or_else(|| targets.first())
}

pub fn is_platform_supported(
    targets: &[ArrowTarget],
    platform: &str,
) -> bool {
    targets.iter().any(|target| target.platform == platform)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINUX: &str = "linux/amd64";
    const WINDOWS: &str = "windows/amd64";
    const MAC: &str = "darwin/arm64";

    #[test]
    fn an_arrow_is_made_for_a_machine_only_when_it_has_its_platform() {
        for (platforms, platform, is_supported, shown) in [
            (&[LINUX, MAC][..], MAC, true, Some(MAC)),
            (&[LINUX, WINDOWS], MAC, false, Some(LINUX)),
            (&[LINUX], LINUX, true, Some(LINUX)),
            (&[], MAC, false, None),
        ] {
            let targets: Vec<ArrowTarget> = platforms
                .iter()
                .map(|platform| ArrowTarget {
                    platform: (*platform).into(),
                    ..ArrowTarget::default()
                })
                .collect();
            let found = target_for_platform(&targets, platform);
            assert_eq!(
                (
                    is_platform_supported(&targets, platform),
                    found.map(|target| target.platform.as_str())
                ),
                (is_supported, shown),
                "{platforms:?} {platform}"
            );
        }
    }
}
