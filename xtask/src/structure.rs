use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::process::Command;

const NO_GPUI: &[&str] = &[
    "quiver-core-client",
    "quiver-state",
    "quiver-release",
    "quiver-arrow-host",
    "quiver-platform",
    "quiver-theme",
];
const FORBIDDEN: &[&str] = &["gpui", "gpui-component", "tauri"];
const ALLOWED_INTERNAL: &[(&str, &[&str])] = &[
    ("quiver-theme", &[]),
    ("quiver-platform", &[]),
    ("quiver-core-client", &[]),
    ("quiver-arrow-host", &["quiver-core-client"]),
    ("quiver-release", &["quiver-core-client", "quiver-platform"]),
    (
        "quiver-state",
        &[
            "quiver-core-client",
            "quiver-release",
            "quiver-arrow-host",
            "quiver-platform",
            "quiver-theme",
        ],
    ),
];

pub fn check_dependency_direction() -> Result<()> {
    let meta = workspace_metadata()?;
    let packages = meta["packages"]
        .as_array()
        .context("no packages in metadata")?;
    let violations: Vec<String> = packages.iter().flat_map(violations_of).collect();
    if !violations.is_empty() {
        bail!(
            "dependency direction violations:\n  {}",
            violations.join("\n  ")
        );
    }
    println!("check-deps: ok ({} crates)", packages.len());
    Ok(())
}

fn workspace_metadata() -> Result<Value> {
    let out = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .output()?;
    if !out.status.success() {
        bail!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Ok(serde_json::from_slice(&out.stdout)?)
}

fn violations_of(package: &Value) -> Vec<String> {
    let name = package["name"].as_str().unwrap_or_default();
    if !name.starts_with("quiver-") && name != "xtask" {
        return Vec::new();
    }
    let dependencies = package["dependencies"].as_array().into_iter().flatten();
    let names = dependencies.filter_map(|dependency| dependency["name"].as_str());
    names
        .flat_map(|dependency| faults_of(name, dependency))
        .collect()
}

fn faults_of(
    name: &str,
    dependency: &str,
) -> impl Iterator<Item = String> {
    let faults = [
        gpui_below_the_ui(name, dependency),
        another_framework(name, dependency),
        wrong_direction(name, dependency),
    ];
    faults.into_iter().flatten()
}

fn gpui_below_the_ui(
    name: &str,
    dependency: &str,
) -> Option<String> {
    let is_forbidden = FORBIDDEN.contains(&dependency) && NO_GPUI.contains(&name);
    is_forbidden.then(|| {
        format!("{name} depends on `{dependency}` (only quiver-ui and quiver-app may use GPUI)")
    })
}

fn another_framework(
    name: &str,
    dependency: &str,
) -> Option<String> {
    let is_forbidden = dependency == "tauri" || dependency.starts_with("tauri-");
    is_forbidden.then(|| format!("{name} depends on `{dependency}` (the app is built on GPUI)"))
}

fn wrong_direction(
    name: &str,
    dependency: &str,
) -> Option<String> {
    let (_, allowed) = ALLOWED_INTERNAL.iter().find(|(from, _)| *from == name)?;
    let is_wrong = dependency.starts_with("quiver-") && !allowed.contains(&dependency);
    is_wrong.then(|| format!("{name} -> {dependency} points the wrong way (allowed: {allowed:?})"))
}
