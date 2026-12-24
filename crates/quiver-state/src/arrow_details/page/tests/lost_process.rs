use super::*;

#[test]
fn a_process_quiver_lost_is_said_and_cannot_be_closed_away() {
    let detail = game(S::Detached);
    let notice = page_of(&input(&detail, &HostDownloads::default()))
        .notice
        .unwrap();
    assert_eq!(notice.source, NoticeSource::LostTrack);
    assert!(!notice.can_be_closed());
}

#[test]
fn a_stop_core_could_not_carry_out_is_told_until_it_is_closed() {
    const NOT_SURE: &str = "the program was started by an earlier version of Quiver \
        and can't be recognised, so it isn't ended";
    let downloads = HostDownloads::default();
    for (state, afterwards) in [
        (S::Detached, Some(NoticeSource::LostTrack)),
        (S::Running, None),
    ] {
        let stop = LastReturn {
            execution_id: Some("stop-1".into()),
            ..failed("_stop", Some(NOT_SURE))
        };
        let detail = ArrowDetail {
            last_return: Some(stop.clone()),
            ..game(state)
        };
        let run = ClosedRun::of(&stop);
        let told = page_of(&input(&detail, &downloads)).notice;
        assert_eq!(
            told,
            Some(PageNotice {
                line: format!("Couldn't stop Game: {NOT_SURE}"),
                short: format!("Couldn't stop: {NOT_SURE}"),
                source: NoticeSource::Run(run.clone()),
                action: None,
            }),
            "{state:?}"
        );
        let closed = BTreeSet::from([run]);
        let left = page_of(&PageInput {
            closed_runs: &closed,
            ..input(&detail, &downloads)
        })
        .notice;
        assert_eq!(left.map(|notice| notice.source), afterwards, "{state:?}");
    }
}

#[test]
fn a_process_quiver_lost_goes_before_any_other_failure_than_a_stop() {
    let detail = ArrowDetail {
        last_return: Some(failed("_execute", None)),
        last_side_return: Some(failed("backup", None)),
        ..game(S::Detached)
    };
    let notice = page_of(&input(&detail, &HostDownloads::default())).notice;
    assert_eq!(notice.unwrap().source, NoticeSource::LostTrack);
}

#[test]
fn a_stop_that_failed_without_a_step_is_told_without_a_reason() {
    let detail = ArrowDetail {
        last_return: Some(LastReturn {
            steps: Vec::new(),
            ..failed("_stop", None)
        }),
        ..game(S::Detached)
    };
    assert_eq!(line_of(&detail).as_deref(), Some("Couldn't stop Game"));
}
