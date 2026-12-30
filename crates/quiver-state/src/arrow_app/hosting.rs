mod hosted;
mod phase;
mod place;
mod seen;

use std::collections::BTreeMap;

use self::hosted::Hosted;
use self::phase::Phase;
use self::place::Place;
use self::seen::answers;
use super::{ClosedWindow, CoreView, WindowCommand};
use crate::arrow_details::banner::{Action, EXECUTE};
use crate::arrow_details::invoke::{StartAnswer, StartRequest};
use crate::domain::{ArrowEntry, ArrowState};
use crate::Result;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArrowWindowsState {
    arrows: BTreeMap<Place, Hosted>,
    asked: Vec<WindowCommand>,
}

fn opens_a_window(request: &StartRequest) -> bool {
    request.action.method() == Some(EXECUTE)
}

fn is_going_on(answer: &Result<StartAnswer>) -> bool {
    matches!(answer, Ok(StartAnswer::Sent | StartAnswer::UnderWay))
}

impl ArrowWindowsState {
    pub fn is_empty(&self) -> bool {
        self.arrows.is_empty() && self.asked.is_empty()
    }

    #[cfg(any(test, feature = "testing"))]
    pub fn holds(
        &self,
        host: &str,
        arrow: &str,
    ) -> bool {
        self.arrows.contains_key(&Place::new(host, arrow))
    }

    pub fn start_asked(
        &mut self,
        request: &StartRequest,
        entry: Option<&ArrowEntry>,
    ) {
        if !opens_a_window(request) {
            return;
        }
        let place = Place::of(request);
        let hosted = self
            .arrows
            .entry(place)
            .or_insert_with(|| Hosted::asked(entry));
        if request.action == Action::Restart {
            hosted.restart(entry);
        }
    }

    pub fn start_answered(
        &mut self,
        request: &StartRequest,
        answer: &Result<StartAnswer>,
    ) {
        let place = Place::of(request);
        if request.action == Action::Stop && !is_going_on(answer) {
            return self.forget_closed(&place);
        }
        let Some(hosted) = self
            .arrows
            .get_mut(&place)
            .filter(|_| opens_a_window(request))
        else {
            return;
        };
        match answer {
            Ok(StartAnswer::Sent) => hosted.sent(),
            Ok(StartAnswer::UnderWay) => {}
            _ if hosted.has_window => hosted.phase = Phase::Open,
            _ if hosted.phase == Phase::Closed => {}
            _ => drop(self.arrows.remove(&place)),
        }
    }

    fn forget_closed(
        &mut self,
        place: &Place,
    ) {
        self.arrows
            .retain(|held, hosted| held != place || hosted.phase != Phase::Closed);
    }

    pub fn open_own_window(
        &mut self,
        host: &str,
        core: &CoreView,
        arrow: &str,
    ) -> bool {
        let place = Place::new(host, arrow);
        if self
            .arrows
            .get(&place)
            .is_some_and(|hosted| hosted.has_window)
        {
            self.asked.push(WindowCommand::BringForward(arrow.into()));
            return true;
        }
        if !core.entry(arrow).is_some_and(answers) {
            return false;
        }
        self.arrows.insert(place, Hosted::open());
        self.asked.push(WindowCommand::Open(arrow.into()));
        true
    }

    pub fn follow(
        &mut self,
        host: &str,
        core: &CoreView,
    ) -> Vec<WindowCommand> {
        let mut commands = std::mem::take(&mut self.asked);
        commands.extend(self.leave_other_hosts(host));
        if *core == CoreView::Away {
            return commands;
        }
        self.arrows.retain(|place, hosted| {
            if place.host != host {
                return true;
            }
            let after = hosted.after(core.entry(&place.arrow));
            commands.extend(hosted.command(&place.arrow, after.as_ref()));
            let is_kept = after.is_some();
            *hosted = after.unwrap_or_else(|| hosted.clone());
            is_kept
        });
        commands
    }

    fn leave_other_hosts(
        &mut self,
        host: &str,
    ) -> Vec<WindowCommand> {
        let arrows = std::mem::take(&mut self.arrows);
        let (here, left): (BTreeMap<_, _>, BTreeMap<_, _>) = arrows
            .into_iter()
            .partition(|(place, hosted)| place.host == host || hosted.waits_for_its_window());
        self.arrows = here;
        left.into_iter()
            .filter(|(_, hosted)| hosted.has_window)
            .map(|(place, _)| WindowCommand::Close(place.arrow))
            .collect()
    }

    pub fn closed_by_person(
        &mut self,
        host: &str,
        core: &CoreView,
        arrow: &str,
    ) -> ClosedWindow {
        let place = Place::new(host, arrow);
        let is_running = core
            .entry(arrow)
            .is_some_and(|entry| entry.state == ArrowState::Running);
        let entry = core.entry(arrow);
        let Some(hosted) = self.arrows.get_mut(&place) else {
            return ClosedWindow::OnlyClosed;
        };
        let is_starting = *core != CoreView::Away && hosted.phase.is_starting();
        if !is_running && !is_starting {
            self.arrows.remove(&place);
            return ClosedWindow::OnlyClosed;
        }
        hosted.lose_window(entry);
        ClosedWindow::StopArrow
    }

    pub fn window_failed(
        &mut self,
        host: &str,
        arrow: &str,
    ) {
        self.arrows.remove(&Place::new(host, arrow));
    }
}

#[cfg(test)]
mod tests;
