use super::*;
use crate::arrow_details::release_variables::{ReleaseFailure, ReleaseResolveErrorKind};

#[test]
fn a_release_without_a_file_for_another_host_names_that_host() {
    let detail = game(S::Ready);
    let failed = FailedTry {
        shown_on: GAME.into(),
        acts_on: GAME.into(),
        tried: Tried::Action(Action::Update),
        failure: TryFailure::ReleaseFailed(ReleaseFailure {
            kind: ReleaseResolveErrorKind::NoAsset,
            detail: String::new(),
        }),
    };
    for (other_host, ending) in [(None, "this computer."), (Some("Lab"), "Lab.")] {
        let page = page_of(&PageInput {
            failed_try: Some(&failed),
            other_host,
            ..input(&detail, &HostDownloads::default())
        });
        let line = page.notice.map(|notice| notice.line);
        let wanted = format!(
            "Couldn't update Game: This Quiver release doesn't include a download for {ending}"
        );
        assert_eq!(line, Some(wanted));
    }
}
