use crate::asset::ReleaseAsset;
use crate::{Error, Result};

fn platform_suffix(os: &str) -> Option<&'static str> {
    match os {
        "linux" => Some(".appimage"),
        "macos" | "darwin" => Some(".dmg"),
        "windows" => Some("-setup.exe"),
        _ => None,
    }
}

const NAMES_OF_AMD64: &[&str] = &["amd64", "x86_64", "x64"];
const NAMES_OF_ARM64: &[&str] = &["arm64", "aarch64"];

fn arch_aliases(arch: &str) -> &'static [&'static str] {
    [NAMES_OF_AMD64, NAMES_OF_ARM64]
        .into_iter()
        .find(|names| names.contains(&arch))
        .unwrap_or_default()
}

fn names_no_arch(name: &str) -> bool {
    !names_arch(name, NAMES_OF_AMD64) && !names_arch(name, NAMES_OF_ARM64)
}

fn names_arch(
    name: &str,
    aliases: &[&str],
) -> bool {
    let lower = name.to_ascii_lowercase();
    aliases.iter().any(|alias| lower.contains(alias))
}

pub fn select_asset<'a>(
    assets: &'a [ReleaseAsset],
    os: &str,
    arch: &str,
) -> Result<&'a ReleaseAsset> {
    let Some(suffix) = platform_suffix(os) else {
        return Err(Error::UnsupportedPlatform(format!(
            "no Quiver bundle is published for {os}"
        )));
    };

    let is_of_the_system =
        |asset: &&ReleaseAsset| asset.name.to_ascii_lowercase().ends_with(suffix);
    let of_the_system = || assets.iter().filter(is_of_the_system);
    let aliases = arch_aliases(arch);
    of_the_system()
        .find(|asset| names_arch(&asset.name, aliases))
        .or_else(|| of_the_system().find(|asset| names_no_arch(&asset.name)))
        .ok_or_else(|| {
            Error::NoAsset(format!(
                "this release publishes no *{suffix} asset for {os}/{arch}"
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::kind::{NO_ASSET, UNSUPPORTED_PLATFORM};

    fn asset(name: &str) -> ReleaseAsset {
        ReleaseAsset {
            name: name.to_string(),
            browser_download_url: format!(
                "https://github.com/rabbytesoftware/quiver.desktop/releases/download/stable-1.0/{name}"
            ),
            digest: None,
        }
    }

    fn full_release() -> Vec<ReleaseAsset> {
        vec![
            asset("quiver-desktop_0.1.0_amd64.AppImage"),
            asset("quiver-desktop_0.1.0_amd64.deb"),
            asset("Quiver_0.1.0_aarch64.dmg"),
            asset("Quiver_0.1.0_x64_en-US.msi"),
            asset("Quiver_0.1.0_x64-setup.exe"),
        ]
    }

    #[test]
    fn linux_takes_the_appimage_and_never_the_deb() {
        let assets = full_release();
        let chosen = select_asset(&assets, "linux", "x86_64").unwrap();
        assert_eq!(chosen.name, "quiver-desktop_0.1.0_amd64.AppImage");
    }

    #[test]
    fn macos_takes_the_dmg() {
        let assets = full_release();
        let chosen = select_asset(&assets, "macos", "aarch64").unwrap();
        assert_eq!(chosen.name, "Quiver_0.1.0_aarch64.dmg");
    }

    #[test]
    fn windows_takes_the_nsis_setup_and_never_the_msi() {
        let assets = full_release();
        let chosen = select_asset(&assets, "windows", "x86_64").unwrap();
        assert_eq!(chosen.name, "Quiver_0.1.0_x64-setup.exe");
    }

    #[test]
    fn architecture_decides_between_two_bundles_of_the_same_kind() {
        let assets = vec![
            asset("Quiver_0.1.0_x64.dmg"),
            asset("Quiver_0.1.0_aarch64.dmg"),
        ];
        assert_eq!(
            select_asset(&assets, "macos", "aarch64").unwrap().name,
            "Quiver_0.1.0_aarch64.dmg"
        );
        assert_eq!(
            select_asset(&assets, "macos", "x86_64").unwrap().name,
            "Quiver_0.1.0_x64.dmg"
        );
    }

    #[test]
    fn a_release_with_one_unnamed_bundle_still_resolves() {
        let assets = vec![asset("Quiver_0.1.0_universal.dmg")];
        assert_eq!(
            select_asset(&assets, "macos", "aarch64").unwrap().name,
            "Quiver_0.1.0_universal.dmg"
        );
    }

    #[test]
    fn a_file_for_another_architecture_is_not_taken() {
        for (os, arch) in [
            ("linux", "aarch64"),
            ("linux", "powerpc64"),
            ("macos", "x86_64"),
            ("windows", "aarch64"),
        ] {
            let err = select_asset(&full_release(), os, arch).unwrap_err();
            assert_eq!(err.kind(), NO_ASSET, "{os}/{arch}");
        }
    }

    #[test]
    fn a_platform_named_as_core_names_it_gets_the_same_file() {
        let assets = full_release();
        for (os, arch, name) in [
            ("linux", "amd64", "quiver-desktop_0.1.0_amd64.AppImage"),
            ("darwin", "arm64", "Quiver_0.1.0_aarch64.dmg"),
            ("windows", "amd64", "Quiver_0.1.0_x64-setup.exe"),
        ] {
            assert_eq!(select_asset(&assets, os, arch).unwrap().name, name);
        }
    }

    #[test]
    fn a_release_with_nothing_for_this_platform_is_an_error() {
        let assets = vec![asset("quiver-desktop_0.1.0_amd64.AppImage")];
        let err = select_asset(&assets, "macos", "aarch64").unwrap_err();
        assert_eq!(err.kind(), NO_ASSET);
    }

    #[test]
    fn an_empty_release_is_an_error_not_a_panic() {
        let err = select_asset(&[], "linux", "x86_64").unwrap_err();
        assert_eq!(err.kind(), NO_ASSET);
    }

    #[test]
    fn a_platform_with_no_bundle_is_named_as_such() {
        let assets = full_release();
        let err = select_asset(&assets, "freebsd", "x86_64").unwrap_err();
        assert_eq!(err.kind(), UNSUPPORTED_PLATFORM);
    }

    #[test]
    fn extension_matching_ignores_case() {
        let assets = vec![asset("Quiver_0.1.0_amd64.appimage")];
        assert_eq!(
            select_asset(&assets, "linux", "x86_64").unwrap().name,
            "Quiver_0.1.0_amd64.appimage"
        );
    }
}
