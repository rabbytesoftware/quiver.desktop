use std::future::Future;
use std::rc::Rc;

use gpui::{App, Context};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::{ActionFailure, StartAnswer, StartRequest};
use quiver_state::arrow_details::{last_run_facts, RunState};
use quiver_state::domain::ArrowEntry;
use quiver_state::extensions::version_shown;
use quiver_state::queries::arrow::fetch_arrow_detail;
use quiver_state::queries::mutations::Mutations;

use super::{UpdateCard, Which};
use crate::bridge::spawn_action;
use crate::views::settings::parts::engine_actions::to_failure;
use crate::views::settings::SettingsView;
use crate::views::starting;

pub(super) fn version_used(
    entries: &[ArrowEntry],
    component: &str,
) -> String {
    version_shown(entries, component)
        .map_or_else(|| component.to_owned(), |entry| entry.namespace.clone())
}

impl SettingsView {
    pub(super) fn card(
        &mut self,
        which: Which,
        cx: &Context<Self>,
    ) -> &mut UpdateCard {
        let host = self.app.read(cx).services.host.id();
        let card = match which {
            Which::Core => &mut self.core,
        };
        card.follow_host(&host);
        card
    }

    fn ask<R: Send + 'static>(
        &mut self,
        which: Which,
        work: impl Future<Output = R> + Send + 'static,
        show: impl FnOnce(&mut UpdateCard, R) + 'static,
        cx: &mut Context<Self>,
    ) {
        let host = self.card(which, cx).host.clone();
        let handle = self.app.read(cx).handle().clone();
        spawn_action(cx, &handle, work, move |view: &mut Self, result, cx| {
            let card = view.card(which, cx);
            if card.host == host {
                show(card, result);
                cx.notify();
            }
        });
    }

    pub(super) fn read_last_run(
        &mut self,
        which: Which,
        row: &ArrowEntry,
        cx: &mut Context<Self>,
    ) {
        let key = (RunState::from(row.state), row.version.clone());
        let card = self.card(which, cx);
        if card.last_run_for.as_ref() == Some(&key) {
            return;
        }
        card.last_run_for = Some(key);
        let api = self.app.read(cx).services.api.clone();
        let namespace = row.namespace.clone();
        let read = async move { fetch_arrow_detail(api.as_ref(), &namespace).await };
        self.ask(
            which,
            read,
            |card, detail| {
                if let Ok(detail) = detail {
                    card.last_run = detail.last_return.as_ref().map(last_run_facts);
                }
            },
            cx,
        );
    }

    pub(super) fn recheck(
        &mut self,
        which: Which,
        cx: &mut Context<Self>,
    ) {
        self.card(which, cx).begin_recheck();
        let services = &self.app.read(cx).services;
        let mutations = Mutations::new(services.api.clone(), services.queries.clone());
        let check = async move { mutations.recheck_arrow(which.namespace()).await };
        self.ask(
            which,
            check,
            |card, found| {
                card.recheck_pending = false;
                match found {
                    Err(err) => card.recheck_error = Some(to_failure(err)),
                    Ok(found) => {
                        let ahead = found.available.map(|version| version.reference);
                        card.available = ahead.filter(|reference| !reference.is_empty());
                    }
                }
            },
            cx,
        );
        cx.notify();
    }

    pub(super) fn run_update(
        &mut self,
        which: Which,
        cx: &mut Context<Self>,
    ) {
        let services = &self.app.read(cx).services;
        let namespace = version_used(&services.arrows.entries(), which.namespace());
        let request = StartRequest::new(&services.host.id(), &namespace, Action::Update);
        self.send_update(which, request, cx);
    }

    fn send_update(
        &mut self,
        which: Which,
        request: StartRequest,
        cx: &mut Context<Self>,
    ) {
        self.card(which, cx).begin_update();
        let model = self.app.read(cx);
        let (starts, handle) = (model.services.starts.clone(), model.handle().clone());
        let sent = request.clone();
        let work = async move { starts.start(&sent).await };
        spawn_action(cx, &handle, work, move |view: &mut Self, answer, cx| {
            view.update_answered(which, request, answer, cx);
        });
        cx.notify();
    }

    pub(super) fn update_answered(
        &mut self,
        which: Which,
        request: StartRequest,
        answer: quiver_state::Result<StartAnswer>,
        cx: &mut Context<Self>,
    ) {
        let card = self.card(which, cx);
        if card.host != request.host {
            return;
        }
        card.update_pending = false;
        match answer {
            Ok(StartAnswer::UpToDate) => card.available = None,
            Ok(StartAnswer::ReleaseFailed(failure)) => {
                card.update_error = Some(ActionFailure {
                    status: None,
                    message: failure.detail,
                });
            }
            Err(err) => card.update_error = Some(to_failure(err)),
            other => self.hand_over(which, request, other, cx),
        }
        cx.notify();
    }

    fn hand_over(
        &mut self,
        which: Which,
        request: StartRequest,
        answer: quiver_state::Result<StartAnswer>,
        cx: &mut Context<Self>,
    ) {
        let view = cx.weak_entity();
        let on_yes = Rc::new(move |allowed: StartRequest, cx: &mut App| {
            view.update(cx, |view, cx| view.send_update(which, allowed, cx))
                .ok();
        });
        self.app.update(cx, |model, cx| {
            starting::answered(model, request, answer, on_yes, cx)
        });
    }
}
