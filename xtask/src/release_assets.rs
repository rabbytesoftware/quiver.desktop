use crate::args::Args;
use crate::checksums::MANIFEST;
use anyhow::{bail, Context, Result};
use std::fs;
use std::path::Path;

const PLATFORM_SUFFIXES: &[(&str, &str)] = &[
    ("linux", ".appimage"),
    ("macos", ".dmg"),
    ("windows", "-setup.exe"),
];
const ARROW_VARIABLES: &[&str] = &["QUIVER_RELEASE_ASSET_URL", "QUIVER_RELEASE_CHECKSUM"];

pub fn problems(
    names: &[String],
    manifest: Option<&str>,
    arrow: Option<&str>,
) -> Vec<String> {
    let mut found = missing_platforms(names);
    match manifest {
        None => found.push(format!("no {MANIFEST}")),
        Some(text) => found.extend(unlisted_installers(names, text)),
    }
    match arrow {
        None => found.push("ARROW.md not found".into()),
        Some(text) => found.extend(undeclared_variables(text)),
    }
    found
}

fn missing_platforms(names: &[String]) -> Vec<String> {
    let is_missing = |suffix: &str| !names.iter().any(|name| ends_with(name, suffix));
    PLATFORM_SUFFIXES
        .iter()
        .filter(|(_, suffix)| is_missing(suffix))
        .map(|(os, suffix)| format!("no *{suffix} asset for {os}"))
        .collect()
}

fn unlisted_installers(
    names: &[String],
    manifest: &str,
) -> Vec<String> {
    let listed: Vec<&str> = manifest
        .lines()
        .filter_map(|line| line.split_whitespace().last())
        .map(|file| file.trim_start_matches("./"))
        .collect();
    names
        .iter()
        .filter(|name| is_installer(name) && !listed.contains(&name.as_str()))
        .map(|name| format!("{MANIFEST} does not list {name}"))
        .collect()
}

fn undeclared_variables(arrow: &str) -> Vec<String> {
    ARROW_VARIABLES
        .iter()
        .filter(|variable| !arrow.contains(**variable))
        .map(|variable| format!("ARROW.md no longer declares {variable}"))
        .collect()
}

fn is_installer(name: &str) -> bool {
    let mut suffixes = PLATFORM_SUFFIXES.iter();
    suffixes.any(|(_, suffix)| ends_with(name, suffix))
}

fn ends_with(
    name: &str,
    suffix: &str,
) -> bool {
    name.to_ascii_lowercase().ends_with(suffix)
}

pub fn run(raw: Vec<String>) -> Result<()> {
    let args = Args::parse(raw, &["arrow"])?;
    let dir = args
        .positional
        .first()
        .context("usage: cargo xtask check-release-assets <dir> [--arrow ARROW.md]")?;
    let names: Vec<String> = fs::read_dir(dir)?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .collect();
    let manifest = fs::read_to_string(Path::new(dir).join(MANIFEST)).ok();
    let arrow = fs::read_to_string(args.flag("arrow").unwrap_or("ARROW.md")).ok();
    let found = problems(&names, manifest.as_deref(), arrow.as_deref());
    if !found.is_empty() {
        bail!("release is not installable:\n  {}", found.join("\n  "));
    }
    println!("check-release-assets: ok ({} files)", names.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    const FULL: &[&str] = &[
        "Quiver_1.0.0_amd64.AppImage",
        "Quiver_1.0.0_universal.dmg",
        "Quiver_1.0.0_x64-setup.exe",
        "checksums.txt",
    ];
    const ARROW: &str = "QUIVER_RELEASE_ASSET_URL QUIVER_RELEASE_CHECKSUM";

    fn manifest() -> String {
        FULL.iter()
            .take(3)
            .map(|n| format!("{}  {n}\n", "0".repeat(64)))
            .collect()
    }

    #[test]
    fn a_complete_release_has_no_problems() {
        assert!(problems(&names(FULL), Some(&manifest()), Some(ARROW)).is_empty());
    }

    #[test]
    fn a_missing_platform_and_manifest_entry_are_reported() {
        let partial = names(&["Quiver_1.0.0_amd64.AppImage", "Quiver_1.0.0_universal.dmg"]);
        let p = problems(
            &partial,
            Some("00  Quiver_1.0.0_amd64.AppImage\n"),
            Some(ARROW),
        );
        assert!(p.iter().any(|m| m.contains("-setup.exe")), "{p:?}");
        assert!(
            p.iter()
                .any(|m| m.contains("does not list Quiver_1.0.0_universal.dmg")),
            "{p:?}"
        );
    }

    #[test]
    fn an_arrow_without_the_app_supplied_variables_is_reported() {
        let p = problems(&names(FULL), Some(&manifest()), Some("nothing"));
        assert_eq!(p.len(), 2, "{p:?}");
    }
}
