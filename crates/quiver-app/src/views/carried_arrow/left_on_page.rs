use std::collections::BTreeMap;
use std::sync::Arc;

use gpui::{App, Entity, Task, Window};
use quiver_state::domain::ArrowDetail;
use quiver_state::sidebar::ArrowNow;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use super::{CarriedArrow, CarriedFrom};
use crate::model::AppModel;
use crate::views::menus::ArrowAsked;
use crate::views::starting::{ask_and_remove, AskedFrom, RemovalAsked};

const AT_ONCE: usize = 1;

pub struct LeftOnPage {
    asking: BTreeMap<String, Task<()>>,
    turns: Arc<Semaphore>,
}

impl Default for LeftOnPage {
    fn default() -> Self {
        Self {
            asking: BTreeMap::new(),
            turns: Arc::new(Semaphore::new(AT_ONCE)),
        }
    }
}

impl LeftOnPage {
    pub fn take(
        &mut self,
        arrow: &CarriedArrow,
        app: &Entity<AppModel>,
        window: &Window,
        cx: &App,
    ) {
        if arrow.came_from != CarriedFrom::Sidebar {
            return;
        }
        let question = self.question_about(arrow, app, window, cx);
        self.asking.insert(arrow.namespace.clone(), question);
    }

    fn question_about(
        &self,
        arrow: &CarriedArrow,
        app: &Entity<AppModel>,
        window: &Window,
        cx: &App,
    ) -> Task<()> {
        let from = AskedFrom::page_of(app.read(cx));
        let asked = ArrowAsked::new(app, &arrow.host, &arrow.namespace);
        let (detail, turns, app) = (asked.read(cx), self.turns.clone(), app.clone());
        window.spawn(cx, async move |cx| {
            let detail = detail.await;
            let Ok(turn) = turns.acquire_owned().await else {
                return;
            };
            let done = cx.update(|window, cx| {
                let removal = removal_now(&asked, detail.as_ref(), from, turn, cx);
                removal.map(|removal| ask_and_remove(&app, removal, window, cx))
            });
            if done.is_err() {
                log::debug!("the window closed before a row left on it was asked about");
            }
        })
    }
}

fn removal_now(
    asked: &ArrowAsked,
    read: Option<&ArrowDetail>,
    from: AskedFrom,
    turn: OwnedSemaphorePermit,
    cx: &App,
) -> Option<RemovalAsked> {
    if !asked.is_on_its_host(cx) {
        return None;
    }
    let allowed = |now: &ArrowNow<'_>, _: &AppModel| now.detail().zip(now.removal_to_ask());
    let (detail, kind) = asked.look_at(read, allowed, cx)?;
    Some(RemovalAsked {
        detail,
        kind,
        from,
        turn,
    })
}
