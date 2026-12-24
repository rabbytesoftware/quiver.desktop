use std::path::PathBuf;

use super::*;

const FILE: &str = "blob:arrow-app://0123abcd.localhost/7f";

fn place(
    folder: &Path,
    name: &str,
) -> DownloadPlace {
    DownloadPlace {
        written: folder.join(format!("{name}.part")),
        file: folder.join(name),
    }
}

fn started(place: &DownloadPlace) -> StartedDownload {
    StartedDownload {
        from: FILE.to_owned(),
        place: place.clone(),
        is_told: false,
    }
}

fn with_two(folder: &Path) -> (UnderWay, [DownloadPlace; 2]) {
    let mut under_way = UnderWay::default();
    let places = ["a", "a (1)"].map(|name| place(folder, name));
    for place in &places {
        under_way.begin(started(place));
    }
    (under_way, places)
}

fn ended(
    written: Option<PathBuf>,
    is_whole: bool,
) -> EndedDownload {
    EndedDownload {
        from: FILE.to_owned(),
        written,
        is_whole,
    }
}

fn ends(
    whole: Option<&DownloadPlace>,
    failed: &[&DownloadPlace],
) -> Ends {
    Ends {
        whole: whole.cloned(),
        discarded: failed.iter().copied().cloned().collect(),
        told: failed.iter().copied().cloned().collect(),
    }
}

#[test]
fn a_file_that_is_named_is_the_one_that_ended() {
    let (mut under_way, [first, second]) = with_two(Path::new("/d"));
    let named = |place: &DownloadPlace| Some(place.written.clone());
    let end = under_way.end(&ended(named(&second), true));
    assert_eq!(end, ends(Some(&second), &[]));
    let end = under_way.end(&ended(named(&second), true));
    assert_eq!(end, ends(None, &[]));
    let end = under_way.end(&ended(named(&first), false));
    assert_eq!(end, ends(None, &[&first]));
}

#[test]
fn of_two_with_one_address_the_whole_one_is_the_longest() {
    let folder = tempfile::tempdir().unwrap();
    let (mut under_way, [first, second]) = with_two(folder.path());
    std::fs::write(&first.written, "half").unwrap();
    std::fs::write(&second.written, "the whole").unwrap();
    assert_eq!(under_way.end(&ended(None, true)), ends(Some(&second), &[]));
    assert_eq!(under_way.end(&ended(None, true)), ends(Some(&first), &[]));
    assert_eq!(under_way.end(&ended(None, true)), ends(None, &[]));
}

#[test]
fn a_failure_waits_until_it_is_sure_which_one_failed() {
    let folder = tempfile::tempdir().unwrap();
    let (mut under_way, [first, second]) = with_two(folder.path());
    std::fs::write(&first.written, "half").unwrap();
    assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
    std::fs::write(&second.written, "the whole").unwrap();
    assert_eq!(
        under_way.end(&ended(None, true)),
        ends(Some(&second), &[&first])
    );

    let (mut under_way, [first, second]) = with_two(folder.path());
    assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
    assert_eq!(
        under_way.end(&ended(None, false)),
        ends(None, &[&first, &second])
    );
}

fn with_one(refusals: usize) -> (UnderWay, DownloadPlace) {
    let mut under_way = UnderWay::default();
    let place = place(Path::new("/d"), "a");
    under_way.begin(started(&place));
    for _ in 0..refusals {
        under_way.refuse(FILE);
    }
    (under_way, place)
}

fn held_and_saved_again(folder: &Path) -> (UnderWay, [DownloadPlace; 2]) {
    let mut under_way = UnderWay::default();
    let [first, second] = ["a", "a (1)"].map(|name| place(folder, name));
    std::fs::write(&first.written, "half").unwrap();
    std::fs::write(&second.written, "the whole").unwrap();
    under_way.begin(started(&first));
    under_way.refuse(FILE);
    assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
    under_way.begin(started(&second));
    (under_way, [first, second])
}

#[test]
fn a_refusal_that_is_reported_is_not_the_end_of_the_one_that_runs() {
    let (mut under_way, running) = with_one(1);
    assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
    assert_eq!(under_way.end(&ended(None, true)), ends(Some(&running), &[]));
}

#[test]
fn a_refusal_that_is_not_reported_is_forgotten_with_the_one_that_ran() {
    let (mut under_way, running) = with_one(1);
    assert_eq!(under_way.end(&ended(None, true)), ends(Some(&running), &[]));
    under_way.begin(started(&running));
    assert_eq!(under_way.end(&ended(None, false)), ends(None, &[&running]));
}

#[test]
fn a_failure_after_a_refusal_counts_from_the_second_one_or_when_the_page_closes() {
    let (mut under_way, running) = with_one(1);
    assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
    assert_eq!(under_way.end(&ended(None, false)), ends(None, &[&running]));

    let (mut under_way, running) = with_one(1);
    assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
    assert_eq!(under_way.take_what_is_left(), ends(None, &[&running]));
}

#[test]
fn a_second_save_does_not_wait_behind_a_failure_that_is_held() {
    let folder = tempfile::tempdir().unwrap();
    let (mut under_way, [first, second]) = held_and_saved_again(folder.path());
    let only_told = Ends {
        told: vec![second.clone()],
        ..Ends::default()
    };
    assert_eq!(under_way.end(&ended(None, false)), only_told);
    let left = Ends {
        whole: None,
        discarded: vec![first.clone(), second.clone()],
        told: vec![first],
    };
    assert_eq!(under_way.take_what_is_left(), left);
}

#[test]
fn a_second_save_is_kept_while_a_failure_is_held_and_that_is_told_at_the_end() {
    let folder = tempfile::tempdir().unwrap();
    let (mut under_way, [first, second]) = held_and_saved_again(folder.path());
    assert_eq!(under_way.end(&ended(None, true)), ends(Some(&second), &[]));
    assert_eq!(under_way.take_what_is_left(), ends(None, &[&first]));
}

#[test]
fn of_two_that_run_the_one_that_goes_on_is_kept_and_the_lost_one_is_told() {
    let folder = tempfile::tempdir().unwrap();
    let (mut under_way, [first, second]) = held_and_saved_again(folder.path());
    assert_eq!(under_way.end(&ended(None, false)).discarded, []);
    let kept = Ends {
        whole: Some(second),
        discarded: vec![first.clone()],
        told: vec![first],
    };
    assert_eq!(under_way.end(&ended(None, true)), kept);
}

#[test]
fn each_of_two_refusals_may_be_reported() {
    let (mut under_way, running) = with_one(2);
    for _ in 0..2 {
        assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
    }
    assert_eq!(under_way.end(&ended(None, true)), ends(Some(&running), &[]));

    let (mut under_way, running) = with_one(2);
    for _ in 0..2 {
        assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
    }
    assert_eq!(under_way.end(&ended(None, false)), ends(None, &[&running]));
}

#[test]
fn a_refusal_while_nothing_runs_excuses_nobody() {
    let mut under_way = UnderWay::default();
    under_way.refuse(FILE);
    let place = place(Path::new("/d"), "a");
    under_way.begin(started(&place));
    assert_eq!(under_way.end(&ended(None, false)), ends(None, &[&place]));
}

#[test]
fn what_never_started_leaves_nothing_behind_for_the_next() {
    let folder = Path::new("/d");
    let mut under_way = UnderWay::default();
    assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
    let place = place(folder, "a");
    under_way.begin(started(&place));
    assert_eq!(under_way.end(&ended(None, true)), ends(Some(&place), &[]));
}

#[test]
fn everything_or_one_file_is_taken_out_at_once() {
    let (mut under_way, [first, second]) = with_two(Path::new("/d"));
    assert_eq!(under_way.take_file(&first.written), Some(first));
    assert!(!under_way.is_over());
    under_way.close();
    assert!(under_way.is_over());
    assert_eq!(under_way.end(&ended(None, false)), ends(None, &[]));
    let left = Ends {
        discarded: vec![second],
        ..Ends::default()
    };
    assert_eq!(under_way.take_what_is_left(), left);
    assert_eq!(under_way.take_what_is_left(), Ends::default());
}

#[test]
fn each_save_that_fails_behind_a_held_failure_is_told_once() {
    let folder = tempfile::tempdir().unwrap();
    let (mut under_way, [first, second]) = held_and_saved_again(folder.path());
    let third = place(folder.path(), "a (2)");
    assert_eq!(
        under_way.end(&ended(None, false)).told,
        std::slice::from_ref(&second)
    );
    under_way.begin(started(&third));
    assert_eq!(
        under_way.end(&ended(None, false)).told,
        std::slice::from_ref(&third)
    );
    let left = Ends {
        whole: None,
        discarded: vec![first.clone(), second, third],
        told: vec![first],
    };
    assert_eq!(under_way.take_what_is_left(), left);
}
