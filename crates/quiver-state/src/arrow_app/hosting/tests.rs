use super::*;
use crate::arrow_details::banner::Action;
use crate::domain::{ActiveRun, ArrowSurface, ConnectionStatus, LastReturn, Outcome, SurfaceMode};
use crate::store::ArrowStore;
use crate::Error;
use WindowCommand::{BringForward, Close, Open, Reload};

const HOST: &str = "local";

fn request(
    name: &str,
    action: Action,
) -> StartRequest {
    StartRequest::new(HOST, name, action)
}

fn start(name: &str) -> StartRequest {
    request(name, Action::Start)
}

fn arrow(
    name: &str,
    state: ArrowState,
    surface: Option<bool>,
) -> ArrowEntry {
    ArrowEntry {
        namespace: name.into(),
        state,
        active_run: Some(ActiveRun {
            surface: surface.map(|ready| ArrowSurface {
                mode: SurfaceMode::Listen,
                path: "/".into(),
                ready,
            }),
            ..ActiveRun::default()
        }),
        ..ArrowEntry::default()
    }
}

fn doom(
    state: ArrowState,
    surface: Option<bool>,
) -> CoreView {
    CoreView::Here(vec![arrow("doom", state, surface)])
}

fn answering() -> CoreView {
    doom(ArrowState::Running, Some(true))
}

fn opened() -> ArrowWindowsState {
    let mut windows = ArrowWindowsState::default();
    windows.start_asked(&start("doom"), None);
    assert_eq!(windows.follow(HOST, &answering()), [Open("doom".into())]);
    windows
}

#[test]
fn a_window_opens_once_when_the_interface_answers() {
    let mut windows = ArrowWindowsState::default();
    windows.start_asked(&start("doom"), None);
    for core in [
        doom(ArrowState::Ready, None),
        doom(ArrowState::Running, None),
        doom(ArrowState::Running, Some(false)),
    ] {
        assert_eq!(windows.follow(HOST, &core), []);
    }
    assert_eq!(windows.follow(HOST, &answering()), [Open("doom".into())]);
    assert_eq!(windows.follow(HOST, &answering()), []);
}

#[test]
fn an_arrow_started_elsewhere_opens_nothing_until_asked() {
    let mut windows = ArrowWindowsState::default();
    assert_eq!(windows.follow(HOST, &answering()), []);
    for expected in [Open("doom".into()), BringForward("doom".into())] {
        assert!(windows.open_own_window(HOST, &answering(), "doom"));
        assert_eq!(windows.follow(HOST, &answering()), [expected]);
        assert_eq!(windows.follow(HOST, &answering()), []);
    }
    let without = doom(ArrowState::Running, None);
    let mut nothing = ArrowWindowsState::default();
    assert!(!nothing.open_own_window(HOST, &without, "doom"));
    assert!(nothing.is_empty());
}

#[test]
fn a_window_is_brought_forward_while_core_is_away() {
    let mut windows = opened();
    assert!(windows.open_own_window(HOST, &CoreView::Away, "doom"));
    assert_eq!(
        windows.follow(HOST, &CoreView::Away),
        [BringForward("doom".into())]
    );
}

#[test]
fn an_arrow_whose_stop_failed_after_its_window_closed_is_opened_again() {
    let mut windows = opened();
    windows.closed_by_person(HOST, &answering(), "doom");
    assert_eq!(windows.follow(HOST, &answering()), []);
    assert!(windows.open_own_window(HOST, &answering(), "doom"));
    assert_eq!(windows.follow(HOST, &answering()), [Open("doom".into())]);
}

#[test]
fn open_while_the_closed_windows_arrow_still_answers_opens_it_until_the_arrow_stops() {
    let mut windows = opened();
    windows.closed_by_person(HOST, &answering(), "doom");
    assert!(windows.open_own_window(HOST, &answering(), "doom"));
    assert_eq!(windows.follow(HOST, &answering()), [Open("doom".into())]);
    let sent = Ok(StartAnswer::Sent);
    windows.start_answered(&request("doom", Action::Stop), &sent);
    assert_eq!(windows.follow(HOST, &answering()), []);
    let core = doom(ArrowState::Stopping, None);
    assert_eq!(windows.follow(HOST, &core), [Close("doom".into())]);
    assert_eq!(windows, ArrowWindowsState::default());
}

#[test]
fn open_once_the_closed_windows_arrow_is_stopping_brings_no_window() {
    let mut windows = opened();
    windows.closed_by_person(HOST, &answering(), "doom");
    let core = doom(ArrowState::Stopping, None);
    assert!(!windows.open_own_window(HOST, &core, "doom"));
    assert_eq!(windows.follow(HOST, &core), []);
}

#[test]
fn a_start_that_fails_or_ends_early_opens_nothing_later() {
    let mut failed = ArrowWindowsState::default();
    failed.start_asked(&start("doom"), None);
    failed.start_answered(&start("doom"), &Err(Error::HostChanged));
    assert_eq!(failed.follow(HOST, &answering()), []);

    let mut ended = ArrowWindowsState::default();
    ended.start_asked(&start("doom"), None);
    ended.follow(HOST, &doom(ArrowState::Running, None));
    ended.follow(HOST, &doom(ArrowState::Ready, None));
    assert_eq!(ended.follow(HOST, &answering()), []);
}

#[test]
fn closing_the_window_stops_the_arrow() {
    let mut windows = opened();
    assert_eq!(
        windows.closed_by_person(HOST, &answering(), "doom"),
        ClosedWindow::StopArrow
    );
    assert_eq!(windows.follow(HOST, &answering()), []);
}

#[test]
fn an_arrow_that_stops_by_itself_closes_its_window() {
    let mut windows = opened();
    assert_eq!(
        windows.follow(HOST, &doom(ArrowState::Ready, None)),
        [Close("doom".into())]
    );
    assert_eq!(windows, ArrowWindowsState::default());
}

#[test]
fn while_core_is_away_a_window_stays_and_closing_it_only_closes_it() {
    let mut windows = opened();
    assert_eq!(windows.follow(HOST, &CoreView::Away), []);
    let mut closed = windows.clone();
    assert_eq!(
        closed.closed_by_person(HOST, &CoreView::Away, "doom"),
        ClosedWindow::OnlyClosed
    );
    assert_eq!(windows.follow(HOST, &answering()), []);
    assert_eq!(
        windows.follow(HOST, &CoreView::Here(vec![])),
        [Close("doom".into())]
    );
}

#[test]
fn core_is_away_until_its_library_was_read() {
    let arrows = ArrowStore::default();
    assert_eq!(
        CoreView::of(ConnectionStatus::Ready, &arrows),
        CoreView::Away
    );
    arrows.set_catalog(&[]);
    assert_eq!(
        CoreView::of(ConnectionStatus::Ready, &arrows),
        CoreView::Here(vec![])
    );
    assert_eq!(
        CoreView::of(ConnectionStatus::Disconnected, &arrows),
        CoreView::Away
    );
}

#[test]
fn any_number_of_arrows_stay_open_until_another_host_is_shown() {
    let names = ["a", "b", "c", "d", "e"];
    let arrows = names.map(|name| arrow(name, ArrowState::Running, Some(true)));
    let mut windows = ArrowWindowsState::default();
    for name in names {
        windows.start_asked(&start(name), None);
    }
    let core = CoreView::Here(arrows.to_vec());
    assert_eq!(
        windows.follow(HOST, &core),
        names.map(|name| Open(name.to_string()))
    );
    assert_eq!(
        windows.follow("home-lab", &CoreView::Away),
        names.map(|name| Close(name.to_string()))
    );
    assert_eq!(windows, ArrowWindowsState::default());
}

#[test]
fn a_start_on_the_new_host_is_not_lost_when_the_old_one_is_left() {
    let mut windows = opened();
    let there = StartRequest::new("home-lab", "doom", Action::Start);
    windows.start_asked(&there, None);
    assert_eq!(
        windows.follow("home-lab", &answering()),
        [Close("doom".into()), Open("doom".into())]
    );
}

#[test]
fn only_a_start_or_a_restart_brings_a_window() {
    for (action, expected) in [
        (Action::Start, vec![Open("doom".into())]),
        (Action::Restart, vec![Open("doom".into())]),
        (Action::Stop, vec![]),
        (Action::Install, vec![]),
        (Action::Run("backup".into()), vec![]),
    ] {
        let mut windows = ArrowWindowsState::default();
        windows.start_asked(&request("doom", action.clone()), None);
        windows.follow(HOST, &doom(ArrowState::Ready, None));
        assert_eq!(windows.follow(HOST, &answering()), expected, "{action:?}");
    }
}

#[test]
fn a_start_waits_for_its_window_only_when_it_was_sent() {
    let opens = vec![Open("doom".to_string())];
    for (answer, expected) in [
        (Ok(StartAnswer::Sent), opens.clone()),
        (Ok(StartAnswer::UnderWay), opens),
        (Ok(StartAnswer::UpToDate), vec![]),
        (Ok(StartAnswer::OpenParent("app".into())), vec![]),
        (Err(Error::HostChanged), vec![]),
    ] {
        let mut windows = ArrowWindowsState::default();
        windows.start_asked(&start("doom"), None);
        windows.start_answered(&start("doom"), &answer);
        assert_eq!(windows.follow(HOST, &answering()), expected, "{answer:?}");
    }
}

#[test]
fn a_stop_that_was_refused_leaves_a_start_alone() {
    let mut windows = ArrowWindowsState::default();
    windows.start_asked(&start("doom"), None);
    let stop = request("doom", Action::Stop);
    windows.start_answered(&stop, &Err(Error::HostChanged));
    assert_eq!(windows.follow(HOST, &answering()), [Open("doom".into())]);
}

fn restart() -> StartRequest {
    request("doom", Action::Restart)
}

fn ended_run(method: &str) -> ArrowEntry {
    ArrowEntry {
        last_return: Some(LastReturn {
            method: method.into(),
            ..LastReturn::default()
        }),
        ..arrow("doom", ArrowState::Ready, None)
    }
}

fn ended(method: &str) -> CoreView {
    CoreView::Here(vec![ended_run(method)])
}

fn starting() -> CoreView {
    doom(ArrowState::Running, Some(false))
}

fn stopping() -> CoreView {
    doom(ArrowState::Stopping, None)
}

#[test]
fn a_restart_keeps_the_window_and_loads_the_page_again() {
    let mut windows = opened();
    windows.start_asked(&restart(), None);
    for core in [answering(), stopping(), ended("_stop"), starting()] {
        assert_eq!(windows.follow(HOST, &core), [], "{core:?}");
    }
    assert_eq!(windows.follow(HOST, &answering()), [Reload("doom".into())]);
    assert_eq!(windows.follow(HOST, &answering()), []);
    assert_eq!(windows, opened());
}

#[test]
fn a_restart_without_a_window_opens_one_for_the_new_run_only() {
    let mut windows = ArrowWindowsState::default();
    windows.start_asked(&restart(), None);
    for core in [answering(), stopping(), starting()] {
        assert_eq!(windows.follow(HOST, &core), [], "{core:?}");
    }
    assert_eq!(windows.follow(HOST, &answering()), [Open("doom".into())]);
}

#[test]
fn a_restart_nobody_saw_between_two_looks_still_loads_the_page_again() {
    let mut windows = opened();
    windows.start_asked(&restart(), None);
    windows.start_answered(&restart(), &Ok(StartAnswer::Sent));
    assert_eq!(windows.follow(HOST, &answering()), [Reload("doom".into())]);
}

type End = (
    &'static str,
    Vec<CoreView>,
    Option<Result<StartAnswer>>,
    CoreView,
);

#[test]
fn a_restart_that_does_not_come_back_closes_the_window() {
    let refused = || Err(Error::HostChanged);
    let close = [Close("doom".to_string())];
    let ends: [End; 4] = [
        (
            "the new run ended at once",
            vec![stopping(), ended("_stop")],
            None,
            ended("_execute"),
        ),
        (
            "somebody stopped it",
            vec![stopping(), starting()],
            None,
            ended("_stop"),
        ),
        (
            "the start was refused",
            vec![stopping()],
            Some(refused()),
            ended("_stop"),
        ),
        (
            "it left the library",
            vec![stopping()],
            None,
            CoreView::Here(vec![]),
        ),
    ];
    for (case, before, answer, last) in ends {
        let mut windows = opened();
        windows.start_asked(&restart(), None);
        for core in before {
            assert_eq!(windows.follow(HOST, &core), [], "{case}");
        }
        if let Some(answer) = answer {
            windows.start_answered(&restart(), &answer);
        }
        assert_eq!(windows.follow(HOST, &last), close, "{case}");
    }
}

#[test]
fn a_restart_that_was_refused_leaves_the_window_as_it_is() {
    let mut windows = opened();
    windows.start_asked(&restart(), None);
    windows.start_answered(&restart(), &Err(Error::HostChanged));
    assert_eq!(windows.follow(HOST, &answering()), []);
    assert_eq!(windows, opened());
}

#[test]
fn closing_the_window_during_a_restart_ends_it() {
    for core in [answering(), stopping(), ended("_stop"), starting()] {
        let mut windows = opened();
        windows.start_asked(&restart(), None);
        windows.follow(HOST, &core);
        let closed = windows.closed_by_person(HOST, &core, "doom");
        assert_eq!(closed, ClosedWindow::StopArrow, "{core:?}");
        assert_eq!(windows.follow(HOST, &ended("_stop")), [], "{core:?}");
        assert_eq!(windows, ArrowWindowsState::default(), "{core:?}");
    }
}

#[test]
fn an_arrow_is_held_until_its_closed_window_has_stopped_it() {
    let mut windows = opened();
    windows.closed_by_person(HOST, &answering(), "doom");
    windows.follow(HOST, &answering());
    assert!(windows.holds(HOST, "doom"));
    assert!(!windows.holds("home-lab", "doom"));
    windows.follow(HOST, &stopping());
    assert!(windows.is_empty());
}

#[test]
fn an_arrow_whose_page_failed_is_no_longer_held() {
    let mut windows = opened();
    windows.window_failed(HOST, "doom");
    assert_eq!(windows, ArrowWindowsState::default());
}

#[test]
fn an_earlier_run_that_ended_does_not_end_a_new_start() {
    let mut windows = ArrowWindowsState::default();
    windows.start_asked(&start("doom"), Some(&ended_run("_execute")));
    assert_eq!(windows.follow(HOST, &ended("_execute")), []);
    assert_eq!(windows.follow(HOST, &answering()), [Open("doom".into())]);
}

fn ran_on(id: &str) -> CoreView {
    CoreView::Here(vec![ArrowEntry {
        last_return: Some(LastReturn {
            execution_id: Some(id.into()),
            method: "_stop".into(),
            outcome: Outcome::Failed,
            ..LastReturn::default()
        }),
        ..arrow("doom", ArrowState::Running, Some(true))
    }])
}

#[test]
fn an_arrow_whose_window_was_closed_and_that_runs_on_can_be_opened_again() {
    let stop = request("doom", Action::Stop);
    let sent = Ok(StartAnswer::Sent);
    let asked = Ok(StartAnswer::OtherPlatform("linux/amd64".into()));
    let refused = Err(Error::HostChanged);
    for (before, answer, after, is_held) in [
        (answering(), &sent, answering(), true),
        (answering(), &refused, answering(), false),
        (answering(), &asked, answering(), false),
        (answering(), &sent, ran_on("1"), false),
        (ran_on("1"), &sent, ran_on("1"), true),
        (ran_on("1"), &sent, ran_on("2"), false),
    ] {
        let mut windows = opened();
        windows.closed_by_person(HOST, &before, "doom");
        windows.start_answered(&stop, answer);
        assert_eq!(windows.follow(HOST, &after), [], "{answer:?} {after:?}");
        assert_eq!(windows.holds(HOST, "doom"), is_held, "{answer:?} {after:?}");
        assert!(windows.open_own_window(HOST, &after, "doom"));
        assert_eq!(windows.follow(HOST, &after), [Open("doom".into())]);
    }
}

#[test]
fn a_restart_whose_stop_failed_keeps_its_window() {
    let mut windows = opened();
    windows.start_asked(&restart(), None);
    assert_eq!(windows.follow(HOST, &stopping()), []);
    assert_eq!(windows.follow(HOST, &ran_on("1")), []);
    windows.start_answered(&restart(), &Err(Error::HostChanged));
    assert_eq!(windows.follow(HOST, &ran_on("1")), []);
    assert_eq!(windows, opened());
}

#[test]
fn a_start_answered_after_coming_back_opens_its_window() {
    let mut windows = ArrowWindowsState::default();
    windows.start_asked(&start("doom"), None);
    assert_eq!(windows.follow("home-lab", &answering()), []);
    assert_eq!(windows.follow(HOST, &doom(ArrowState::Ready, None)), []);
    windows.start_answered(&start("doom"), &Ok(StartAnswer::Sent));
    assert_eq!(windows.follow(HOST, &answering()), [Open("doom".into())]);
}
