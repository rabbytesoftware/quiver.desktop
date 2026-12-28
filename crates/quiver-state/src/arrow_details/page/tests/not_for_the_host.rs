use super::*;
use crate::arrow_details::banner::ActionRow;
use crate::domain::{ArrowTarget, AvailableVersion};

const MAC: &str = "darwin/arm64";

fn made_for(platforms: &[&str]) -> ArrowDetail {
    let target = |platform: &&str| ArrowTarget {
        platform: (*platform).into(),
        ..ArrowTarget::default()
    };
    ArrowDetail {
        targets: platforms.iter().map(target).collect(),
        ..game(S::Absent)
    }
}

fn told(
    detail: &ArrowDetail,
    platform: &str,
) -> (Option<Action>, bool, Option<PageNotice>) {
    let page = page_of(&PageInput {
        platform,
        ..input(detail, &HostDownloads::default())
    });
    let is_off = page.row.is_off(&Action::Install);
    (page.row.main, is_off, page.notice)
}

fn unfit() -> PageNotice {
    let line = "Not made for macOS · arm64".to_owned();
    PageNotice {
        short: line.clone(),
        line,
        source: NoticeSource::Unfit,
        action: None,
    }
}

#[test]
fn install_is_off_and_says_why_only_when_no_target_is_for_the_host() {
    let install = || Some(Action::Install);
    for user_installed in [false, true] {
        let shown = |platforms: &[&str], host| {
            let detail = ArrowDetail {
                user_installed,
                ..made_for(platforms)
            };
            told(&detail, host)
        };
        assert_eq!(shown(&[PLATFORM], MAC), (install(), true, Some(unfit())));
        for (platforms, host) in [(&[PLATFORM, MAC][..], MAC), (&[], MAC), (&[PLATFORM], "")] {
            assert_eq!(shown(platforms, host), (install(), false, None), "{host}");
        }
    }
}

#[test]
fn a_release_ahead_may_be_for_the_host() {
    let detail = ArrowDetail {
        available: Some(AvailableVersion {
            reference: "v2".into(),
            commit: String::new(),
        }),
        ..made_for(&[PLATFORM])
    };
    assert_eq!(told(&detail, MAC), (Some(Action::Install), false, None));
}

#[test]
fn an_installed_arrow_is_not_told_that_it_does_not_fit() {
    let detail = ArrowDetail {
        state: S::Ready,
        ..made_for(&[PLATFORM])
    };
    let (_, is_off, notice) = told(&detail, MAC);
    assert_eq!((is_off, notice), (false, None));
}

#[test]
fn another_version_is_offered_without_the_reason_of_this_one() {
    let detail = made_for(&[PLATFORM]);
    let page = page_of(&PageInput {
        platform: MAC,
        ..input(&detail, &HostDownloads::default())
    });
    let offered = page.for_a_version_not_read();
    let expected = ArrowPage {
        row: ActionRow {
            is_unfit: false,
            ..page.row.clone()
        },
        notice: None,
        ..page.clone()
    };
    assert_eq!(offered, expected);
}
