use super::*;
use crate::arrow_details::banner::Action;
use crate::domain::{ActiveRun, ArrowSurface, ConnectionStatus, SurfaceMode};
use crate::store::ArrowStore;
use crate::Error;
use WindowCommand::{BringForward, Close, Open};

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
    windows.start_asked(&start("doom"));
    assert_eq!(windows.follow(&answering()), [Open("doom".into())]);
    windows
}

#[test]
fn a_window_opens_once_when_the_interface_answers() {
    let mut windows = ArrowWindowsState::default();
    windows.start_asked(&start("doom"));
    for core in [
        doom(ArrowState::Ready, None),
        doom(ArrowState::Running, None),
        doom(ArrowState::Running, Some(false)),
    ] {
        assert_eq!(windows.follow(&core), []);
    }
    assert_eq!(windows.follow(&answering()), [Open("doom".into())]);
    assert_eq!(windows.follow(&answering()), []);
}

#[test]
fn an_arrow_started_elsewhere_opens_nothing_until_asked() {
    let mut windows = ArrowWindowsState::default();
    assert_eq!(windows.follow(&answering()), []);
    assert_eq!(
        windows.open_own_window(&answering(), "doom"),
        Some(Open("doom".into()))
    );
    assert_eq!(
        windows.open_own_window(&answering(), "doom"),
        Some(BringForward("doom".into()))
    );
    let without = doom(ArrowState::Running, None);
    assert_eq!(
        ArrowWindowsState::default().open_own_window(&without, "doom"),
        None
    );
}

#[test]
fn a_start_that_fails_or_ends_early_opens_nothing_later() {
    let mut failed = ArrowWindowsState::default();
    failed.start_asked(&start("doom"));
    failed.start_answered(&start("doom"), &Err(Error::HostChanged), HOST);
    assert_eq!(failed.follow(&answering()), []);

    let mut ended = ArrowWindowsState::default();
    ended.start_asked(&start("doom"));
    ended.follow(&doom(ArrowState::Running, None));
    ended.follow(&doom(ArrowState::Ready, None));
    assert_eq!(ended.follow(&answering()), []);
}

#[test]
fn closing_the_window_stops_the_arrow() {
    let mut windows = opened();
    assert_eq!(
        windows.closed_by_person(&answering(), "doom"),
        ClosedWindow::StopArrow
    );
    assert_eq!(windows.follow(&answering()), []);
}

#[test]
fn an_arrow_that_stops_by_itself_closes_its_window() {
    let mut windows = opened();
    assert_eq!(
        windows.follow(&doom(ArrowState::Ready, None)),
        [Close("doom".into())]
    );
    assert_eq!(windows, ArrowWindowsState::default());
}

#[test]
fn while_core_is_away_a_window_stays_and_closing_it_only_closes_it() {
    let mut windows = opened();
    assert_eq!(windows.follow(&CoreView::Away), []);
    let mut closed = windows.clone();
    assert_eq!(
        closed.closed_by_person(&CoreView::Away, "doom"),
        ClosedWindow::OnlyClosed
    );
    assert_eq!(windows.follow(&answering()), []);
    assert_eq!(
        windows.follow(&CoreView::Here(vec![])),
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
fn any_number_of_arrows_stay_open_and_quitting_closes_them_without_a_stop() {
    let names = ["a", "b", "c", "d", "e"];
    let arrows = names.map(|name| arrow(name, ArrowState::Running, Some(true)));
    let mut windows = ArrowWindowsState::default();
    names
        .iter()
        .for_each(|name| windows.start_asked(&start(name)));
    let core = CoreView::Here(arrows.to_vec());
    assert_eq!(
        windows.follow(&core),
        names.map(|name| Open(name.to_string()))
    );
    assert_eq!(windows.quit(), names.map(|name| Close(name.to_string())));
    assert_eq!(windows, ArrowWindowsState::default());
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
        windows.start_asked(&request("doom", action.clone()));
        assert_eq!(windows.follow(&answering()), expected, "{action:?}");
    }
}

#[test]
fn a_start_waits_for_its_window_only_when_it_was_sent_on_this_host() {
    let opens = vec![Open("doom".to_string())];
    for (answer, host, expected) in [
        (Ok(StartAnswer::Sent), HOST, opens.clone()),
        (Ok(StartAnswer::UnderWay), HOST, opens),
        (Ok(StartAnswer::Sent), "home-lab", vec![]),
        (Ok(StartAnswer::UpToDate), HOST, vec![]),
        (Ok(StartAnswer::OpenParent("app".into())), HOST, vec![]),
        (Err(Error::HostChanged), HOST, vec![]),
    ] {
        let mut windows = ArrowWindowsState::default();
        windows.start_asked(&start("doom"));
        windows.start_answered(&start("doom"), &answer, host);
        assert_eq!(windows.follow(&answering()), expected, "{answer:?} {host}");
    }
}

#[test]
fn a_stop_that_was_refused_leaves_a_start_alone() {
    let mut windows = ArrowWindowsState::default();
    windows.start_asked(&start("doom"));
    let stop = request("doom", Action::Stop);
    windows.start_answered(&stop, &Err(Error::HostChanged), HOST);
    assert_eq!(windows.follow(&answering()), [Open("doom".into())]);
}
