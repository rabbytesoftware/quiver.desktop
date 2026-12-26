use super::manifest_lines::ManifestLines;
use crate::domain::{ArrowCredit, ArrowRequirement, ArrowTarget, ArrowVariable, VariableType};
use crate::tile::PlatformFamily;

const SOURCE: &str = include_str!("../../../../ARROW.md");
const PICTURE_ENDS: &str = "</p>";
const MANIFEST_BEGINS: &str = "```arrow";
const MANIFEST_ENDS: &str = "```";
const EVERY_PLATFORM: &str = "*";
const LINE_ENDS_ON_WINDOWS: &str = "\r\n";
const LINE_ENDS: &str = "\n";

#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct OwnArrow {
    pub(super) readme: String,
    pub(super) tags: Vec<String>,
    pub(super) license: String,
    pub(super) url: String,
    pub(super) maintainers: Vec<ArrowCredit>,
    pub(super) variables: Vec<ArrowVariable>,
    pub(super) targets: Vec<ArrowTarget>,
}

fn maintainer(lines: &ManifestLines<'_>) -> Option<ArrowCredit> {
    Some(ArrowCredit {
        name: lines.text("name")?,
        email: lines.text("email"),
        url: lines.text("url"),
    })
}

fn variable(lines: &ManifestLines<'_>) -> Option<ArrowVariable> {
    Some(ArrowVariable {
        name: lines.text("name")?,
        description: lines.text("description").unwrap_or_default(),
        var_type: VariableType::String,
        default: lines.text("default"),
        values: None,
        min: None,
        max: None,
        sensitive: None,
    })
}

fn targets(lines: &ManifestLines<'_>) -> Vec<ArrowTarget> {
    let needs = lines.under(EVERY_PLATFORM).under("requirements");
    let amount = |key| needs.text(key)?.parse().ok();
    let requirement = ArrowRequirement {
        cpu_cores: amount("cpu_cores").unwrap_or_default(),
        memory_gb: amount("ram_gb").unwrap_or_default(),
        disk_gb: amount("disk_gb").unwrap_or_default(),
    };
    let target = |family: PlatformFamily| ArrowTarget {
        platform: family.wire_name().into(),
        requirement,
        ..ArrowTarget::default()
    };
    PlatformFamily::ALL.map(target).into()
}

impl OwnArrow {
    pub(super) fn shipped() -> Self {
        Self::of(SOURCE)
    }

    fn of(shipped: &str) -> Self {
        let source = shipped.replace(LINE_ENDS_ON_WINDOWS, LINE_ENDS);
        let (prose, rest) = source.split_once(MANIFEST_BEGINS).unwrap_or((&source, ""));
        let (_, readme) = prose.split_once(PICTURE_ENDS).unwrap_or(("", prose));
        let manifest = rest.split(MANIFEST_ENDS).next().unwrap_or_default();
        let lines = ManifestLines::of(manifest);
        let metadata = lines.under("metadata");
        let maintainers = metadata.under("maintainers").items();
        let variables = lines.under("variables").items();
        Self {
            readme: readme.trim().into(),
            tags: metadata.list("tags"),
            license: metadata.text("license").unwrap_or_default(),
            url: metadata.text("url").unwrap_or_default(),
            maintainers: maintainers.iter().filter_map(maintainer).collect(),
            variables: variables.iter().filter_map(variable).collect(),
            targets: targets(&lines.under("targets")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_file_says_everything_the_page_shows() {
        let arrow = OwnArrow::shipped();
        assert!(arrow.readme.starts_with("## About Quiver\n"));
        assert!(arrow.readme.ends_with("from a single desktop interface."));
        assert_eq!(arrow.tags, ["quiver"]);
        assert_eq!(
            (arrow.license.as_str(), arrow.url.as_str()),
            (
                "GPL-3.0",
                "https://github.com/rabbytesoftware/quiver.desktop"
            )
        );
        let rabbyte = ArrowCredit {
            name: "Rabbyte Software".into(),
            email: None,
            url: Some("https://char2cs.net".into()),
        };
        assert_eq!(arrow.maintainers, [rabbyte]);
        let targets = arrow.targets.iter();
        let targets: Vec<_> = targets
            .map(|target| (target.platform.as_str(), target.requirement))
            .collect();
        let needs = ArrowRequirement {
            cpu_cores: 1.0,
            memory_gb: 1.0,
            disk_gb: 1.0,
        };
        assert_eq!(
            targets,
            ["linux", "darwin", "windows"].map(|os| (os, needs))
        );
    }

    #[test]
    fn a_checkout_with_the_line_ends_of_windows_says_the_same() {
        let as_written = SOURCE.replace(LINE_ENDS_ON_WINDOWS, LINE_ENDS);
        let on_windows = as_written.replace(LINE_ENDS, LINE_ENDS_ON_WINDOWS);
        assert_eq!(OwnArrow::of(&on_windows), OwnArrow::of(&as_written));
    }

    #[test]
    fn every_variable_has_its_words_and_only_the_release_lacks_a_default() {
        let variables = OwnArrow::shipped().variables;
        let found: Vec<_> = variables
            .iter()
            .map(|variable| (variable.name.as_str(), variable.default.is_some()))
            .collect();
        assert_eq!(
            found,
            [
                ("QUIVER_DESKTOP_DETECT_COMMAND", true),
                ("QUIVER_DESKTOP_DETECT_COMMAND_DARWIN", true),
                ("QUIVER_DESKTOP_DETECT_COMMAND_WINDOWS", true),
                ("QUIVER_DESKTOP_APPIMAGE_PATH", true),
                ("QUIVER_RELEASE_ASSET_URL", false),
                ("QUIVER_RELEASE_CHECKSUM", false),
            ]
        );
        assert!(variables
            .iter()
            .all(|variable| variable.description.len() > 40));
    }
}
