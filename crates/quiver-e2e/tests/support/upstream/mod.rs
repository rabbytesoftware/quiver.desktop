mod gate;
mod release_options;

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::support::env::{optional, required};
pub use gate::Gate;
pub use release_options::ReleaseOptions;

pub struct Upstream {
    state: PathBuf,
    core_manifest: Option<PathBuf>,
    core_assets: Option<PathBuf>,
    core_asset: Option<String>,
    log: Option<PathBuf>,
}

const CORE_REPO: &str = "rabbytesoftware/quiver.core";
const DESKTOP_REPO: &str = "rabbytesoftware/quiver.desktop";

impl Upstream {
    pub fn load() -> Self {
        Self {
            state: PathBuf::from(required("QUIVER_E2E_UPSTREAM_STATE")),
            core_manifest: optional("QUIVER_E2E_CORE_MANIFEST").map(PathBuf::from),
            core_assets: optional("QUIVER_E2E_CORE_ASSETS").map(PathBuf::from),
            core_asset: optional("QUIVER_E2E_CORE_ASSET"),
            log: optional("QUIVER_E2E_UPSTREAM_LOG").map(PathBuf::from),
        }
    }

    pub fn core_tags() -> Vec<String> {
        required("QUIVER_E2E_CORE_TAGS")
            .split_whitespace()
            .map(String::from)
            .collect()
    }

    pub fn built_asset(
        &self,
        tag: &str,
    ) -> PathBuf {
        self.core_assets
            .as_ref()
            .expect("QUIVER_E2E_CORE_ASSETS")
            .join(tag)
            .join(self.core_asset.as_ref().expect("QUIVER_E2E_CORE_ASSET"))
    }

    fn bare(
        &self,
        repo: &str,
    ) -> PathBuf {
        self.state.join("git").join(format!("{repo}.git"))
    }

    fn tag(
        &self,
        repo: &str,
        name: &str,
    ) {
        let tagged = Command::new(required("QUIVER_E2E_TAG_RELEASE"))
            .arg(self.bare(repo))
            .arg(name)
            .output()
            .expect("run tag-release.sh");
        let said = String::from_utf8_lossy(&tagged.stderr);
        assert!(tagged.status.success(), "tag {repo} {name}: {said}");
    }

    pub fn publish_core_release(
        &self,
        tag: &str,
    ) -> PathBuf {
        self.publish_core_release_with(tag, ReleaseOptions::default())
    }

    pub fn publish_core_release_with(
        &self,
        tag: &str,
        options: ReleaseOptions,
    ) -> PathBuf {
        let asset_name = self.core_asset.clone().expect("QUIVER_E2E_CORE_ASSET");
        let raw = self.state.join("raw").join(CORE_REPO).join(tag);
        std::fs::create_dir_all(&raw).expect("raw dir");
        std::fs::copy(
            self.core_manifest
                .as_ref()
                .expect("QUIVER_E2E_CORE_MANIFEST"),
            raw.join("ARROW.md"),
        )
        .expect("copy manifest");

        let release = self.state.join("releases").join(CORE_REPO).join(tag);
        if release.exists() {
            std::fs::remove_dir_all(&release).expect("clear the release");
        }
        std::fs::create_dir_all(&release).expect("release dir");
        let asset = release.join(&asset_name);
        let built = self.built_asset(options.binary_of.unwrap_or(tag));
        if options.unhealthy {
            std::fs::write(
                &asset,
                format!(
                    "#!/bin/sh\nif [ \"$1\" = self-update ]; then exec {:?} self-update \"$2\"; fi\nexec sleep 600\n",
                    built.display().to_string()
                ),
            )
            .expect("write the unhealthy asset");
        } else {
            std::fs::copy(&built, &asset)
                .unwrap_or_else(|e| panic!("copy {}: {e}", built.display()));
        }
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&asset, std::fs::Permissions::from_mode(0o755))
                .expect("chmod the asset");
        }
        let sum = if options.wrong_checksum {
            "0".repeat(64)
        } else {
            sha256(&asset)
        };
        std::fs::write(
            release.join("checksums.txt"),
            format!("{sum}  ./{asset_name}\n"),
        )
        .expect("checksums");
        std::fs::write(
            self.state.join("releases").join(CORE_REPO).join("LATEST"),
            format!("{tag}\n"),
        )
        .expect("LATEST");
        self.tag(CORE_REPO, tag);
        asset
    }

    pub fn publish_desktop_release(
        &self,
        tag: &str,
        app: &str,
    ) {
        let manifest = PathBuf::from(required("QUIVER_E2E_DESKTOP_MANIFEST"));
        self.publish_manifest(DESKTOP_REPO, tag, &manifest);
        let release = self.state.join("releases").join(DESKTOP_REPO).join(tag);
        std::fs::create_dir_all(&release).expect("release dir");
        let arch = std::env::consts::ARCH;
        let asset = release.join(format!("Quiver_{tag}_{arch}.AppImage"));
        std::fs::write(asset, app).expect("write the asset of Quiver");
    }

    pub fn publish_repo_tag(
        &self,
        repo: &str,
        tag: &str,
    ) {
        let from = self
            .state
            .join("raw")
            .join(repo)
            .join("develop")
            .join("ARROW.md");
        let to = self.state.join("raw").join(repo).join(tag);
        std::fs::create_dir_all(&to).expect("raw tag dir");
        std::fs::copy(from, to.join("ARROW.md")).expect("copy manifest");
        self.tag(repo, tag);
    }

    pub fn publish_manifest(
        &self,
        repo: &str,
        tag: &str,
        manifest: &Path,
    ) {
        let raw = self.state.join("raw").join(repo).join(tag);
        std::fs::create_dir_all(&raw).expect("raw tag dir");
        std::fs::copy(manifest, raw.join("ARROW.md")).expect("copy manifest");
        self.tag(repo, tag);
    }

    pub fn hold(
        &self,
        repo: &str,
        tag: &str,
        asset: &str,
    ) -> Gate {
        let release = self.state.join("releases").join(repo).join(tag);
        assert!(release.join(asset).is_file(), "{repo} {tag} has no {asset}");
        Gate::before_the_second_half(&release, asset)
    }

    pub fn last_range(
        &self,
        request_path: &str,
    ) -> Option<String> {
        let requests = self.requests(request_path);
        let last = requests.last().expect("a request");
        last["range"].as_str().map(String::from)
    }

    pub fn hits(
        &self,
        request_path: &str,
    ) -> usize {
        self.requests(request_path).len()
    }

    fn requests(
        &self,
        request_path: &str,
    ) -> Vec<serde_json::Value> {
        let log = self.log.as_ref().expect("QUIVER_E2E_UPSTREAM_LOG");
        let log = std::fs::read_to_string(log).expect("the log of the stand-in");
        log.lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter(|entry| entry["event"] == "request" && entry["path"] == request_path)
            .collect()
    }
}

fn sha256(file: &Path) -> String {
    let out = Command::new("sha256sum")
        .arg(file)
        .output()
        .expect("sha256sum");
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_string()
}
