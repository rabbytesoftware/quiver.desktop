use std::process::Command;

use anyhow::{bail, Context, Result};

use crate::core_version::{is_digits, rank_key, resolve_channel};

const USAGE: &str =
    "usage: cargo xtask release-tag <latest | stable <branch> | prerelease <branch>>";
const STABLE: &str = "stable";
const PARTS_OF_A_SERIES: usize = 2;

pub fn run(raw: Vec<String>) -> Result<()> {
    println!("{}", answer(&published_tags()?, &raw)?);
    Ok(())
}

fn published_tags() -> Result<Vec<String>> {
    let out = Command::new("git").args(["tag", "-l"]).output()?;
    if !out.status.success() {
        bail!(
            "git tag -l: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let listed = String::from_utf8(out.stdout).context("git tag -l")?;
    Ok(listed.lines().map(str::to_string).collect())
}

fn answer(
    tags: &[String],
    asked: &[String],
) -> Result<String> {
    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
    match asked.as_slice() {
        ["latest"] => resolve_channel(tags, STABLE),
        ["stable", branch] => stable_tag(tags, branch),
        ["prerelease", branch] => prerelease_tag(tags, branch),
        _ => bail!(USAGE),
    }
}

fn stable_tag(
    tags: &[String],
    branch: &str,
) -> Result<String> {
    let version = match beta_version(branch)? {
        Some(version) => version.to_string(),
        None => latest_stable(tags)?,
    };
    let series = series_of(&version);
    let is_in_series = |tag: &&String| version_in(tag).is_some_and(|own| series_of(own) == series);
    let in_series: Vec<String> = tags.iter().filter(is_in_series).cloned().collect();
    if in_series.is_empty() {
        return Ok(format!("stable-{series}"));
    }
    Ok(format!(
        "stable-{}",
        next_patch(&latest_stable(&in_series)?)?
    ))
}

fn prerelease_tag(
    tags: &[String],
    branch: &str,
) -> Result<String> {
    let name = match beta_version(branch)? {
        Some(version) => format!("beta-{version}"),
        None => format!("hotfix-{}", next_patch(&latest_stable(tags)?)?),
    };
    let is_built_again = |tag: &str| {
        let count = tag
            .strip_prefix(&name)
            .and_then(|rest| rest.strip_prefix('-'));
        count.is_some_and(is_digits)
    };
    let built = tags
        .iter()
        .filter(|tag| **tag == name || is_built_again(tag));
    match built.count() {
        0 => Ok(name),
        count => Ok(format!("{name}-{count}")),
    }
}

fn beta_version(branch: &str) -> Result<Option<&str>> {
    if branch.starts_with("hotfix/") {
        return Ok(None);
    }
    let Some(version) = branch.strip_prefix("beta/") else {
        bail!("unrecognized branch {branch}");
    };
    if !version.contains(['.', '-']) || rank_key(version).is_none() {
        bail!("{branch} names no series: use beta/<YY.M> or beta/<YYYY-MM-DD>");
    }
    Ok(Some(version))
}

fn latest_stable(tags: &[String]) -> Result<String> {
    let latest = resolve_channel(tags, STABLE)?;
    let version = version_in(&latest).context("a stable tag without a version")?;
    Ok(version.to_string())
}

fn version_in(tag: &str) -> Option<&str> {
    let version = tag.strip_prefix("stable-")?;
    rank_key(version).map(|_| version)
}

fn series_of(version: &str) -> String {
    let parts = match version.contains('-') {
        true => 1,
        false => PARTS_OF_A_SERIES,
    };
    let parts: Vec<&str> = version.split('.').take(parts).collect();
    parts.join(".")
}

fn next_patch(version: &str) -> Result<String> {
    let series = series_of(version);
    let patch: u32 = match version[series.len()..].strip_prefix('.') {
        Some(patch) => patch.parse()?,
        None => 0,
    };
    Ok(format!("{series}.{}", patch + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DESKTOP: &[&str] = &["beta-2026-10-13", "nightly-rolling", "stable-2026-10-13"];
    const CORE: &[&str] = &[
        "beta-2026-09-27",
        "beta-2026-10-13",
        "beta-26.5",
        "beta-26.5-1",
        "nightly-latest",
        "stable-2026-10-13",
        "stable-26.5",
        "stable-26.5.1",
    ];

    fn tag(
        tags: &[&str],
        asked: &[&str],
    ) -> String {
        let [tags, asked] = [tags, asked].map(|list| {
            let owned = list.iter().map(|text| text.to_string());
            owned.collect::<Vec<_>>()
        });
        answer(&tags, &asked).unwrap_or_else(|err| err.to_string())
    }

    #[test]
    fn a_stable_release_opens_its_series_or_patches_it() {
        let patched = [DESKTOP, &["stable-2026-10-13.1"]].concat();
        for (tags, branch, expected) in [
            (DESKTOP, "beta/2026-10-13", "stable-2026-10-13.1"),
            (&patched[..], "beta/2026-10-13", "stable-2026-10-13.2"),
            (DESKTOP, "beta/2026-11-01", "stable-2026-11-01"),
            (DESKTOP, "hotfix/crash", "stable-2026-10-13.1"),
            (CORE, "beta/26.5", "stable-26.5.2"),
            (CORE, "beta/26.6", "stable-26.6"),
            (CORE, "hotfix/crash", "stable-2026-10-13.1"),
            (&["stable-26.5.1"][..], "hotfix/crash", "stable-26.5.2"),
        ] {
            assert_eq!(tag(tags, &["stable", branch]), expected, "{branch}");
        }
    }

    #[test]
    fn a_prerelease_counts_how_often_it_was_built() {
        let again = [DESKTOP, &["hotfix-2026-10-13.1"]].concat();
        for (tags, branch, expected) in [
            (DESKTOP, "beta/2026-10-13", "beta-2026-10-13-1"),
            (DESKTOP, "beta/2026-11-01", "beta-2026-11-01"),
            (DESKTOP, "hotfix/crash", "hotfix-2026-10-13.1"),
            (&again[..], "hotfix/crash", "hotfix-2026-10-13.1-1"),
            (CORE, "beta/26.5", "beta-26.5-2"),
        ] {
            assert_eq!(tag(tags, &["prerelease", branch]), expected, "{branch}");
        }
    }

    #[test]
    fn the_latest_stable_is_the_one_quiver_offers() {
        assert_eq!(tag(DESKTOP, &["latest"]), "stable-2026-10-13");
        let later = [CORE, &["stable-26.11"]].concat();
        assert_eq!(tag(&later, &["latest"]), "stable-26.11");
    }

    #[test]
    fn what_names_no_release_is_refused() {
        for (tags, asked, reason) in [
            (
                &[][..],
                &["stable", "hotfix/x"][..],
                "no stable release found",
            ),
            (DESKTOP, &["stable", "feat/x"], "unrecognized branch feat/x"),
            (
                DESKTOP,
                &["prerelease", "beta/2026-13-01"],
                "beta/2026-13-01 names no series: use beta/<YY.M> or beta/<YYYY-MM-DD>",
            ),
            (DESKTOP, &["stable"], USAGE),
        ] {
            assert_eq!(tag(tags, asked), reason);
        }
    }
}
