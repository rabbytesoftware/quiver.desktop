use std::path::PathBuf;
use std::process::Command;

const TAG_ENV: &str = "QUIVER_DESKTOP_RELEASE_TAG";

const BAKED_ENV: &str = "QUIVER_DESKTOP_BUILD_TAG";

fn main() {
    if let Some(tag) = release_tag_candidate() {
        println!("cargo:rustc-env={BAKED_ENV}={tag}");
    }
    emit_build_stamps();

    println!("cargo:rerun-if-env-changed={TAG_ENV}");
    for var in [COMMIT_ENV, LABEL_ENV, "SOURCE_DATE_EPOCH", "GITHUB_SHA"] {
        println!("cargo:rerun-if-env-changed={var}");
    }
    println!("cargo:rerun-if-changed=build.rs");
    track_git_head();
}

const COMMIT_ENV: &str = "QUIVER_DESKTOP_STAMP_COMMIT";

const LABEL_ENV: &str = "QUIVER_DESKTOP_STAMP_LABEL";

fn emit_build_stamps() {
    if let Some(commit) = commit_candidate() {
        println!("cargo:rustc-env=QUIVER_DESKTOP_BUILD_COMMIT={commit}");
    }
    if let Some(epoch) = built_at_epoch() {
        println!("cargo:rustc-env=QUIVER_DESKTOP_BUILD_EPOCH={epoch}");
    }
    if let Some(label) = env_nonempty(LABEL_ENV) {
        println!("cargo:rustc-env=QUIVER_DESKTOP_BUILD_LABEL={label}");
    }
}

fn env_nonempty(name: &str) -> Option<String> {
    let raw = std::env::var(name).ok()?;
    let trimmed = raw.trim().to_owned();
    (!trimmed.is_empty()).then_some(trimmed)
}

fn commit_candidate() -> Option<String> {
    env_nonempty(COMMIT_ENV)
        .or_else(|| env_nonempty("GITHUB_SHA"))
        .or_else(|| {
            let out = Command::new("git")
                .args(["rev-parse", "HEAD"])
                .output()
                .ok()?;
            if !out.status.success() {
                return None;
            }
            let sha = String::from_utf8(out.stdout).ok()?.trim().to_owned();
            (!sha.is_empty()).then_some(sha)
        })
}

fn built_at_epoch() -> Option<u64> {
    if let Some(raw) = env_nonempty("SOURCE_DATE_EPOCH") {
        return raw.parse().ok();
    }
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs())
}

fn release_tag_candidate() -> Option<String> {
    env_tag().or_else(git_exact_tag)
}

fn env_tag() -> Option<String> {
    let raw = std::env::var(TAG_ENV).ok()?;
    let trimmed = raw.trim().to_owned();
    (!trimmed.is_empty()).then_some(trimmed)
}

fn git_exact_tag() -> Option<String> {
    let out = Command::new("git")
        .args(["describe", "--tags", "--exact-match", "HEAD"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let tag = String::from_utf8(out.stdout).ok()?.trim().to_owned();
    (!tag.is_empty()).then_some(tag)
}

fn track_git_head() {
    if let Some(git_dir) = git_path("--git-dir") {
        emit_if_present(git_dir.join("HEAD"));
    }
    if let Some(common) = git_path("--git-common-dir") {
        emit_if_present(common.join("packed-refs"));
        emit_if_present(common.join("refs").join("tags"));
    }
}

fn git_path(flag: &str) -> Option<PathBuf> {
    let out = Command::new("git")
        .args(["rev-parse", flag])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let path = String::from_utf8(out.stdout).ok()?.trim().to_owned();
    if path.is_empty() {
        return None;
    }
    std::fs::canonicalize(path).ok()
}

fn emit_if_present(path: PathBuf) {
    if path.exists() {
        println!("cargo:rerun-if-changed={}", path.display());
    }
}
