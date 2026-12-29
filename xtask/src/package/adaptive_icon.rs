use super::command::run;
use anyhow::{ensure, Context, Result};
use std::fs;
use std::path::Path;

const SOURCE: &str = "installer/icons/quiver.icon";
const NAME: &str = "quiver";
const COMPILED: &str = "Assets.car";
const NEEDED_XCODE: &str = "the adaptive icon needs Xcode 26.4 or newer";

pub fn compile(
    out: &Path,
    resources: &Path,
) -> Result<()> {
    let work = out.join("actool");
    if work.exists() {
        fs::remove_dir_all(&work)?;
    }
    fs::create_dir_all(&work)?;
    run_actool(&work).context(NEEDED_XCODE)?;
    take_compiled(&work, resources)
}

pub fn check(app: &Path) -> Result<()> {
    let compiled = app.join("Contents/Resources").join(COMPILED);
    ensure!(
        compiled.is_file(),
        "{} is missing: macOS 26 would draw its own dark icon",
        compiled.display()
    );
    let plist = app.join("Contents/Info.plist");
    let text =
        fs::read_to_string(&plist).with_context(|| format!("reading {}", plist.display()))?;
    ensure!(
        text.contains(&plist_entry()),
        "{} doesn't name the icon {NAME} as CFBundleIconName: macOS 26 would draw its own dark icon",
        plist.display()
    );
    Ok(())
}

fn run_actool(work: &Path) -> Result<()> {
    let partial_plist = work.join("partial.plist");
    run(
        "xcrun",
        &[
            "actool",
            SOURCE,
            "--compile",
            work.to_str().context("non-utf8 path")?,
            "--output-partial-info-plist",
            partial_plist.to_str().context("non-utf8 path")?,
            "--app-icon",
            NAME,
            "--include-all-app-icons",
            "--enable-on-demand-resources",
            "NO",
            "--development-region",
            "en",
            "--target-device",
            "mac",
            "--minimum-deployment-target",
            "11.0",
            "--platform",
            "macosx",
        ],
    )
}

fn take_compiled(
    work: &Path,
    resources: &Path,
) -> Result<()> {
    let compiled = work.join(COMPILED);
    ensure!(
        compiled.is_file(),
        "actool wrote no {}: {NEEDED_XCODE}",
        compiled.display()
    );
    fs::copy(&compiled, resources.join(COMPILED))
        .with_context(|| format!("copying {}", compiled.display()))?;
    Ok(())
}

fn plist_entry() -> String {
    format!("<key>CFBundleIconName</key><string>{NAME}</string>")
}

#[cfg(test)]
mod tests {
    use super::super::macos::info_plist;
    use super::*;
    use serde_json::{json, Value};
    use std::path::PathBuf;

    fn source() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(SOURCE)
    }

    fn write_app(
        app: &Path,
        plist: &str,
    ) {
        fs::create_dir_all(app.join("Contents/Resources")).unwrap();
        fs::write(app.join("Contents/Resources/Assets.car"), b"compiled").unwrap();
        fs::write(app.join("Contents/Info.plist"), plist).unwrap();
    }

    #[test]
    fn the_plist_names_the_icon_by_the_stem_of_its_source() {
        let source = source();
        let stem = source.file_stem().unwrap().to_str().unwrap();
        let plist = info_plist("1.2.3");
        let (_, after) = plist
            .split_once("<key>CFBundleIconName</key><string>")
            .unwrap();
        let (named, _) = after.split_once("</string>").unwrap();
        assert_eq!((named, NAME), (stem, stem));
    }

    #[test]
    fn the_dark_look_of_the_source_is_a_yellow_arrow() {
        let text = fs::read_to_string(source().join("icon.json")).unwrap();
        let icon: Value = serde_json::from_str(&text).unwrap();
        let looks = icon["groups"][0]["layers"][0]["fill-specializations"]
            .as_array()
            .unwrap();
        let dark: Vec<_> = looks
            .iter()
            .filter(|look| look["appearance"] == "dark")
            .collect();
        let yellow = json!({
            "appearance": "dark",
            "value": { "solid": "display-p3:0.96631,0.79248,0.41357,1.00000" }
        });
        assert_eq!(dark, [&yellow]);
    }

    #[test]
    fn a_compile_that_wrote_nothing_names_the_xcode_it_needs() {
        let folder = tempfile::tempdir().unwrap();
        let refused = take_compiled(folder.path(), folder.path()).unwrap_err();
        let compiled = folder.path().join("Assets.car");
        assert_eq!(
            refused.to_string(),
            format!("actool wrote no {}: {NEEDED_XCODE}", compiled.display())
        );
    }

    #[test]
    fn an_app_with_the_icon_and_its_name_passes() {
        let folder = tempfile::tempdir().unwrap();
        write_app(folder.path(), &info_plist("1.2.3"));
        check(folder.path()).unwrap();
    }

    #[test]
    fn an_app_without_the_compiled_icon_is_refused() {
        let folder = tempfile::tempdir().unwrap();
        write_app(folder.path(), &info_plist("1.2.3"));
        let compiled = folder.path().join("Contents/Resources").join("Assets.car");
        fs::remove_file(&compiled).unwrap();
        assert_eq!(
            check(folder.path()).unwrap_err().to_string(),
            format!(
                "{} is missing: macOS 26 would draw its own dark icon",
                compiled.display()
            )
        );
    }

    #[test]
    fn an_app_that_does_not_name_the_icon_is_refused() {
        let folder = tempfile::tempdir().unwrap();
        write_app(
            folder.path(),
            &info_plist("1.2.3").replace(&plist_entry(), ""),
        );
        let plist = folder.path().join("Contents").join("Info.plist");
        assert_eq!(
            check(folder.path()).unwrap_err().to_string(),
            format!(
                "{} doesn't name the icon quiver as CFBundleIconName: macOS 26 would draw its own dark icon",
                plist.display()
            )
        );
    }
}
