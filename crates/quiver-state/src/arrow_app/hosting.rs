use std::collections::BTreeMap;

use super::{ClosedWindow, CoreView, WindowCommand};
use crate::domain::{ArrowEntry, ArrowState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hosted {
    Starting,
    Running,
    Open,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArrowWindowsState {
    arrows: BTreeMap<String, Hosted>,
}

fn is_running(entry: Option<&ArrowEntry>) -> bool {
    entry.is_some_and(|entry| entry.state == ArrowState::Running)
}

fn answers(entry: Option<&ArrowEntry>) -> bool {
    entry
        .and_then(|entry| entry.active_run.as_ref())
        .and_then(|run| run.surface.as_ref())
        .is_some_and(|surface| surface.ready)
}

fn next(
    hosted: Hosted,
    entry: Option<&ArrowEntry>,
) -> Option<Hosted> {
    match (hosted, is_running(entry), answers(entry)) {
        (Hosted::Open, true, _) | (_, true, true) => Some(Hosted::Open),
        (_, true, false) => Some(Hosted::Running),
        (Hosted::Starting, false, _) => Some(Hosted::Starting),
        (Hosted::Running | Hosted::Open, false, _) => None,
    }
}

fn command(
    arrow: &str,
    before: Hosted,
    after: Option<Hosted>,
) -> Option<WindowCommand> {
    match (before, after) {
        (Hosted::Starting | Hosted::Running, Some(Hosted::Open)) => {
            Some(WindowCommand::Open(arrow.into()))
        }
        (Hosted::Open, None) => Some(WindowCommand::Close(arrow.into())),
        _ => None,
    }
}

impl ArrowWindowsState {
    pub fn started_here(
        &mut self,
        arrow: &str,
    ) {
        self.arrows.entry(arrow.into()).or_insert(Hosted::Starting);
    }

    pub fn start_failed(
        &mut self,
        arrow: &str,
    ) {
        self.arrows
            .retain(|name, hosted| name != arrow || *hosted == Hosted::Open);
    }

    pub fn can_open(
        core: &CoreView,
        arrow: &str,
    ) -> bool {
        answers(core.entry(arrow))
    }

    pub fn open_own_window(
        &mut self,
        core: &CoreView,
        arrow: &str,
    ) -> Option<WindowCommand> {
        if self.arrows.get(arrow) == Some(&Hosted::Open) {
            return Some(WindowCommand::BringForward(arrow.into()));
        }
        if !Self::can_open(core, arrow) {
            return None;
        }
        self.arrows.insert(arrow.into(), Hosted::Open);
        Some(WindowCommand::Open(arrow.into()))
    }

    pub fn follow(
        &mut self,
        core: &CoreView,
    ) -> Vec<WindowCommand> {
        if *core == CoreView::Away {
            return Vec::new();
        }
        let mut commands = Vec::new();
        self.arrows.retain(|arrow, hosted| {
            let after = next(*hosted, core.entry(arrow));
            commands.extend(command(arrow, *hosted, after));
            *hosted = after.unwrap_or(*hosted);
            after.is_some()
        });
        commands
    }

    pub fn closed_by_person(
        &mut self,
        core: &CoreView,
        arrow: &str,
    ) -> ClosedWindow {
        self.arrows.remove(arrow);
        match is_running(core.entry(arrow)) {
            true => ClosedWindow::StopArrow,
            false => ClosedWindow::OnlyClosed,
        }
    }

    pub fn quit(&mut self) -> Vec<WindowCommand> {
        std::mem::take(&mut self.arrows)
            .into_iter()
            .filter(|(_, hosted)| *hosted == Hosted::Open)
            .map(|(arrow, _)| WindowCommand::Close(arrow))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ActiveRun, ArrowSurface, ConnectionStatus, SurfaceMode};
    use crate::store::ArrowStore;
    use WindowCommand::{BringForward, Close, Open};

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
        windows.started_here("doom");
        assert_eq!(windows.follow(&answering()), [Open("doom".into())]);
        windows
    }

    #[test]
    fn a_window_opens_once_when_the_interface_answers() {
        let mut windows = ArrowWindowsState::default();
        windows.started_here("doom");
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
        failed.started_here("doom");
        failed.start_failed("doom");
        assert_eq!(failed.follow(&answering()), []);

        let mut ended = ArrowWindowsState::default();
        ended.started_here("doom");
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
        names.iter().for_each(|name| windows.started_here(name));
        let core = CoreView::Here(arrows.to_vec());
        assert_eq!(
            windows.follow(&core),
            names.map(|name| Open(name.to_string()))
        );
        assert_eq!(windows.quit(), names.map(|name| Close(name.to_string())));
        assert_eq!(windows, ArrowWindowsState::default());
    }
}
