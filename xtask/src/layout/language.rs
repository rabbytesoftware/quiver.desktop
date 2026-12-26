use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Language {
    Rust,
    LikeC,
    Python,
    Shell,
    Nsis,
    PowerShell,
    Markup,
}

impl Language {
    pub(super) fn of(path: &Path) -> Option<Self> {
        let name = path.file_name()?.to_str()?;
        let extension = path.extension().and_then(|extension| extension.to_str());
        match extension.unwrap_or(name) {
            "rs" => Some(Self::Rust),
            "js" | "json" | "rc" => Some(Self::LikeC),
            "py" => Some(Self::Python),
            "sh" | "yml" | "yaml" | "toml" | "desktop" | "Makefile" | "Dockerfile"
            | ".gitignore" => Some(Self::Shell),
            "nsi" | "nsh" => Some(Self::Nsis),
            "ps1" => Some(Self::PowerShell),
            "md" | "svg" | "xml" | "html" | "plist" | "in" => Some(Self::Markup),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_known_by_its_extension_or_its_name() {
        for (path, wanted) in [
            ("crates/a/src/page.rs", Some(Language::Rust)),
            ("crates/a/windows/quiver.rc", Some(Language::LikeC)),
            ("docker/e2e/Dockerfile", Some(Language::Shell)),
            ("Makefile", Some(Language::Shell)),
            (".github/workflows/ci.yml", Some(Language::Shell)),
            ("installer/hooks.nsh", Some(Language::Nsis)),
            ("LICENSE", None),
            ("Cargo.toml", Some(Language::Shell)),
            ("docker/e2e/results/.gitignore", Some(Language::Shell)),
            ("installer/core-channels.json", Some(Language::LikeC)),
            ("docs/architecture.md", Some(Language::Markup)),
            ("installer/macos/Info.plist.in", Some(Language::Markup)),
            ("Cargo.lock", None),
        ] {
            assert_eq!(Language::of(Path::new(path)), wanted, "{path}");
        }
    }
}
