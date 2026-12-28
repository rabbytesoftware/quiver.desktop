use std::collections::BTreeMap;

use gpui::{App, Entity, Task, Window};
use quiver_state::arrow_details::removal::Removal;
use quiver_state::domain::ArrowDetail;
use quiver_state::sidebar::{ArrowNow, MenuCommand};

use super::{CarriedArrow, CarriedFrom};
use crate::model::AppModel;
use crate::views::menus::ArrowAsked;
use crate::views::starting::{ask_and_remove, AskedFrom, RemovalAsked};

#[derive(Default)]
pub struct LeftOnPage {
    asking: BTreeMap<String, Task<()>>,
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
        let question = question_about(arrow, app, window, cx);
        self.asking.insert(arrow.namespace.clone(), question);
    }
}

fn question_about(
    arrow: &CarriedArrow,
    app: &Entity<AppModel>,
    window: &Window,
    cx: &App,
) -> Task<()> {
    let from = AskedFrom::page_of(app.read(cx));
    let asked = ArrowAsked::new(app, &arrow.host, &arrow.namespace);
    let (detail, app) = (asked.read(cx), app.clone());
    window.spawn(cx, async move |cx| {
        let detail = detail.await;
        let at_its_turn = move |cx: &mut App| removal_now(&asked, detail.as_ref(), from, cx);
        match cx.update(|window, cx| ask_and_remove(&app, at_its_turn, window, cx)) {
            Ok(question) => question.await,
            Err(_) => log::debug!("the window closed before a row left on it was asked about"),
        }
    })
}

fn removal_now(
    asked: &ArrowAsked,
    read: Option<&ArrowDetail>,
    from: AskedFrom,
    cx: &mut App,
) -> Option<RemovalAsked> {
    if !asked.is_on_its_host(cx) {
        let leaves = MenuCommand::Remove(Removal::RemoveFromLibrary);
        asked.refuse_on_another_host(&leaves, read, cx);
        return None;
    }
    let allowed = |now: &ArrowNow<'_>, _: &AppModel| now.detail().zip(now.removal_to_ask());
    let (detail, kind) = asked.look_at(read, allowed, cx)?;
    Some(RemovalAsked { detail, kind, from })
}
