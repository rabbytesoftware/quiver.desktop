use super::*;
use crate::domain::{
    example_step, ActiveRun, LastReturn, RuntimeUpdate, StepDownload, StepProgress, StepStatus,
};

const GAME: &str = "github.com/acme/game@stable";
const JAVA: &str = "github.com/acme/java@21";

fn step(
    index: u32,
    status: StepStatus,
    download: Option<StepDownload>,
) -> StepProgress {
    StepProgress {
        index,
        download,
        ..example_step(index, "Work", status)
    }
}

fn download(
    state: DownloadState,
    place: u32,
) -> Option<StepDownload> {
    Some(StepDownload {
        state,
        place,
        received: 40,
        total: Some(100),
    })
}

fn runs(
    row: &str,
    method: &str,
    steps: Vec<StepProgress>,
) -> RuntimeUpdate {
    RuntimeUpdate {
        namespace: row.into(),
        active_run: Some(ActiveRun {
            method: method.into(),
            variables: [("REF".into(), "v2".into())].into(),
            steps,
            ..ActiveRun::default()
        }),
        ..RuntimeUpdate::default()
    }
}

fn ended(
    row: &str,
    method: &str,
    outcome: Outcome,
) -> RuntimeUpdate {
    RuntimeUpdate {
        namespace: row.into(),
        last_return: Some(LastReturn {
            execution_id: Some("1".into()),
            method: method.into(),
            outcome,
            ..LastReturn::default()
        }),
        ..RuntimeUpdate::default()
    }
}

#[test]
fn where_a_job_stands_follows_from_its_download() {
    use DownloadStage as Stage;
    for (state, stage) in [
        (DownloadState::Waiting, Stage::Waiting),
        (DownloadState::Loading, Stage::Downloading),
        (DownloadState::Paused, Stage::Paused),
    ] {
        let mut under_way = UnderWay::default();
        let steps = vec![step(0, StepStatus::Running, download(state, 3))];
        under_way.hear(&runs(GAME, "_install", steps), 0);
        let expected = DownloadJob {
            id: GAME.into(),
            namespace: GAME.into(),
            target_ref: "v2".into(),
            stage,
            position: Some(3),
            received: 40,
            total: Some(100),
            ..DownloadJob::default()
        };
        assert_eq!(under_way.jobs(), [expected]);
    }
}

#[test]
fn a_job_at_its_other_steps_has_the_size_of_what_was_loaded() {
    let loaded = step(
        0,
        StepStatus::Completed,
        download(DownloadState::Loading, 0),
    );
    for (steps, received, total) in [
        (
            vec![loaded, step(1, StepStatus::Running, None)],
            100,
            Some(100),
        ),
        (vec![step(0, StepStatus::Running, None)], 0, None),
    ] {
        let mut under_way = UnderWay::default();
        under_way.hear(&runs(GAME, "_update", steps), 0);
        let expected = DownloadJob {
            id: GAME.into(),
            namespace: GAME.into(),
            verb: DownloadVerb::Update,
            target_ref: "v2".into(),
            stage: DownloadStage::Installing,
            received,
            total,
            ..DownloadJob::default()
        };
        assert_eq!(under_way.jobs(), [expected]);
    }
}

#[test]
fn an_update_that_belongs_to_a_switch_is_told_as_one_to_its_end() {
    let mut under_way = UnderWay::default();
    under_way.begin_switch(GAME);
    let verbs = |under_way: &UnderWay| -> Vec<(DownloadVerb, DownloadStage)> {
        let jobs = under_way.jobs();
        jobs.iter().map(|job| (job.verb, job.stage)).collect()
    };
    under_way.hear(&runs(GAME, "_update", vec![]), 0);
    let switching = (DownloadVerb::Switch, DownloadStage::Installing);
    assert_eq!(verbs(&under_way), [switching]);
    under_way.hear(&ended(GAME, "_update", Outcome::Failed), 0);
    let failed = (DownloadVerb::Switch, DownloadStage::Failed);
    assert_eq!(verbs(&under_way), [failed]);
    under_way.hear(&runs(GAME, "_update", vec![]), 0);
    let updating = (DownloadVerb::Update, DownloadStage::Installing);
    assert_eq!(verbs(&under_way), [updating, failed]);
}

#[test]
fn a_start_is_a_job_while_core_installs_what_it_needs() {
    let stages = |under_way: &UnderWay| -> Vec<(String, DownloadStage)> {
        let jobs = under_way.jobs().into_iter();
        jobs.map(|job| (job.namespace, job.stage)).collect()
    };
    let installs = |row: &str| (row.to_owned(), DownloadStage::Installing);
    let mut under_way = UnderWay::default();
    let start = StartUnderWay {
        verb: DownloadVerb::Install,
        needs: vec!["github.com/acme/java".into()],
    };
    under_way.begin_start(GAME, start);
    assert_eq!(stages(&under_way), []);
    under_way.hear(&runs(JAVA, "_install", vec![]), 0);
    assert_eq!(stages(&under_way), [installs(JAVA), installs(GAME)]);
    under_way.hear(&runs(GAME, "_install", vec![]), 0);
    assert_eq!(stages(&under_way), [installs(GAME), installs(JAVA)]);
    under_way.hear(&ended(GAME, "_install", Outcome::Cancelled), 0);
    assert_eq!(stages(&under_way), [installs(JAVA)]);
}

#[test]
fn a_start_that_ended_leaves_no_job() {
    let mut under_way = UnderWay::default();
    let start = StartUnderWay {
        verb: DownloadVerb::Install,
        needs: vec![JAVA.into()],
    };
    under_way.begin_start(GAME, start);
    under_way.hear(&runs(JAVA, "_install", vec![]), 0);
    under_way.end_start(GAME);
    let jobs = under_way.jobs().into_iter().map(|job| job.namespace);
    assert_eq!(jobs.collect::<Vec<_>>(), [JAVA]);
}
