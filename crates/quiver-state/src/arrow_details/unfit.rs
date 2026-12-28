use crate::domain::{is_platform_supported, ArrowDetail, ArrowEntry};

pub fn is_unfit(
    made_for: &[String],
    host: &str,
) -> bool {
    let is_known = !made_for.is_empty() && !host.is_empty();
    is_known && made_for.iter().all(|platform| platform != host)
}

pub fn is_unfit_row(
    row: &ArrowEntry,
    host: &str,
) -> bool {
    row.startable != Some(true) && is_unfit(&row.compatible_os, host)
}

pub fn has_no_target(
    detail: &ArrowDetail,
    host: &str,
) -> bool {
    let is_known = !detail.targets.is_empty() && !host.is_empty();
    is_known && !is_platform_supported(&detail.targets, host)
}

pub fn is_unfit_as_read(
    detail: &ArrowDetail,
    host: &str,
) -> bool {
    detail.available.is_none() && has_no_target(detail, host)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ArrowTarget, AvailableVersion};

    const LINUX: &str = "linux/amd64";
    const MAC: &str = "darwin/arm64";

    #[test]
    fn only_a_known_host_that_is_not_among_the_targets_is_unfit() {
        for (made_for, host, expected) in [
            (&[LINUX][..], MAC, true),
            (&[LINUX, MAC], MAC, false),
            (&[], MAC, false),
            (&[LINUX], "", false),
        ] {
            let platforms: Vec<String> = made_for.iter().map(|name| (*name).into()).collect();
            let targets = platforms.iter().map(|platform| ArrowTarget {
                platform: platform.clone(),
                ..ArrowTarget::default()
            });
            let detail = ArrowDetail {
                targets: targets.collect(),
                ..ArrowDetail::default()
            };
            let found = (is_unfit(&platforms, host), is_unfit_as_read(&detail, host));
            assert_eq!(found, (expected, expected), "{made_for:?} {host}");
            assert_eq!(has_no_target(&detail, host), expected);
            let ahead = ArrowDetail {
                available: Some(AvailableVersion {
                    reference: "v2".into(),
                    commit: String::new(),
                }),
                ..detail
            };
            assert!(!is_unfit_as_read(&ahead, host), "{made_for:?} {host}");
        }
    }

    #[test]
    fn a_row_that_starts_on_the_host_fits_whatever_the_list_of_its_arrow_says() {
        for (startable, expected) in [(None, true), (Some(false), true), (Some(true), false)] {
            let row = ArrowEntry {
                compatible_os: vec![LINUX.into()],
                startable,
                ..ArrowEntry::default()
            };
            assert_eq!(is_unfit_row(&row, MAC), expected, "{startable:?}");
        }
    }
}
