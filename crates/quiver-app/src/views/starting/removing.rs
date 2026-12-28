use std::future::Future;

use gpui::{App, Context, Entity, Task, Window};
use quiver_state::arrow_details::invoke::Starts;
use quiver_state::arrow_details::removal::{can_still_go, is_still_offered, Removal as Kind};
use quiver_state::arrow_details::tries::{Tried, TryEnd, TryFailure};
use quiver_state::domain::{ArrowDetail, ArrowEntry};
use quiver_state::extensions::removal_question;
use quiver_state::store::ArrowStore;
use quiver_state::Error;

use super::refusing::{is_without_core, refuse_removal, refuse_without_core};
use super::{AskedFrom, RemovalAsked};
use crate::bridge::spawn_action;
use crate::model::AppModel;
use crate::views::removal::{self, AskedRemoval, Asking};

#[derive(Clone)]
struct Removal {
    host: String,
    arrow: String,
    row: Option<ArrowEntry>,
    name: String,
    kind: Kind,
    from: AskedFrom,
}

impl Removal {
    fn new(
        model: &AppModel,
        namespace: &str,
        kind: Kind,
        from: AskedFrom,
    ) -> Self {
        let arrows = &model.services.arrows;
        let row = arrows.row_of_card(namespace);
        let arrow = row.as_ref().map_or(namespace, |row| &row.namespace);
        Self {
            host: model.services.host.id(),
            arrow: arrow.into(),
            name: arrows.name_of(arrow),
            row,
            kind,
            from,
        }
    }

    fn is_overtaken_since(
        &self,
        asked_about: &ArrowDetail,
        model: &AppModel,
    ) -> bool {
        let services = &model.services;
        if services.host.id() != self.host {
            return false;
        }
        let row = services.arrows.row_of_card(&self.arrow);
        let listed = row.as_ref().map_or(&self.arrow, |row| &row.namespace);
        let downloads = services.downloads.of(&self.host);
        let job = downloads.active_job(listed);
        !is_still_offered(self.kind, asked_about, row.as_ref(), job)
    }

    fn can_still_be_asked(
        &self,
        model: &AppModel,
    ) -> bool {
        let arrows = &model.services.arrows;
        if model.services.host.id() != self.host || arrows.is_being_removed(&self.arrow) {
            return false;
        }
        let row = arrows.row_of_card(&self.arrow);
        can_still_go(self.kind, self.row.as_ref(), row.as_ref())
    }

    fn asking(
        self,
        app: Entity<AppModel>,
        cx: &mut App,
    ) -> Option<Asking> {
        if app.read(cx).services.host.id() != self.host {
            app.update(cx, |model, cx| self.refuse_on_another_host(model, cx));
            return None;
        }
        let model = app.read(cx);
        if !self.can_still_be_asked(model) {
            log::info!("{} can no longer be removed", self.arrow);
            return None;
        }
        let question = removal_question(&model.services.arrows.entries(), &self.arrow, self.kind);
        let arrow = self.arrow.clone();
        let on_yes = Box::new(move |cx: &mut App| {
            let removal = self.clone();
            app.update(cx, |model, cx| removal.go(model, cx));
        });
        Some(Asking {
            arrow,
            question,
            on_yes,
        })
    }

    fn send<W>(
        self,
        number: u64,
        model: &AppModel,
        remove: impl FnOnce(Starts, String, String) -> W,
        cx: &mut Context<AppModel>,
    ) where
        W: Future<Output = TryEnd> + Send + 'static,
    {
        let starts = model.services.starts.clone();
        let work = remove(starts, self.host.clone(), self.arrow.clone());
        spawn_action(cx, model.handle(), work, move |model, end, cx| {
            self.ended(number, model, end, cx);
        });
    }

    fn go(
        self,
        model: &mut AppModel,
        cx: &mut Context<AppModel>,
    ) {
        if model.services.host.id() != self.host {
            log::warn!("{} is on {}, which is not in use", self.arrow, self.host);
            return self.refuse_on_another_host(model, cx);
        }
        if is_without_core(model) {
            return refuse_without_core(model, self.title(model), cx);
        }
        let begun = model.services.arrows.begin_removal(&self.arrow, self.kind);
        let Some(number) = begun else {
            return log::info!("{} is being removed already", self.arrow);
        };
        self.from.close_its_dialog(model, cx);
        model.landings.forget(&self.host, &self.arrow);
        match self.kind {
            Kind::Uninstall => {
                let remove = |starts: Starts, host: String, arrow: String| async move {
                    let answer = starts.uninstall(&host, &arrow).await;
                    TryEnd::of_removal(&answer)
                };
                self.send(number, model, remove, cx);
            }
            Kind::RemoveFromLibrary => {
                let remove = |starts: Starts, host: String, arrow: String| async move {
                    let answer = starts.remove_from_library(&host, &arrow).await;
                    TryEnd::of_leaving(&answer)
                };
                self.send(number, model, remove, cx);
            }
        }
    }

    fn go_if_still_offered(
        self,
        asked_about: &ArrowDetail,
        model: &mut AppModel,
        cx: &mut Context<AppModel>,
    ) {
        if self.is_overtaken_since(asked_about, model) {
            return log::info!("{} no longer allows its removal", self.arrow);
        }
        self.go(model, cx);
    }

    fn title(
        &self,
        model: &AppModel,
    ) -> String {
        tried(self.kind).failed_line(&self.name, &model.translator)
    }

    fn refuse(
        &self,
        failure: &TryFailure,
        model: &mut AppModel,
        cx: &mut Context<AppModel>,
    ) {
        let arrow = (self.arrow.as_str(), self.name.as_str());
        refuse_removal(model, &tried(self.kind), arrow, failure, cx);
    }

    fn refuse_on_another_host(
        &self,
        model: &mut AppModel,
        cx: &mut Context<AppModel>,
    ) {
        self.refuse(&TryFailure::Failed(Error::HostChanged), model, cx);
    }

    fn accepted(
        &self,
        number: u64,
        arrows: &ArrowStore,
    ) {
        arrows.removal_accepted(number);
        if arrows.is_being_removed(&self.arrow) {
            arrows.refresh_catalog();
        }
    }

    fn ended(
        self,
        number: u64,
        model: &mut AppModel,
        end: TryEnd,
        cx: &mut Context<AppModel>,
    ) {
        cx.notify();
        let arrows = &model.services.arrows;
        let failure = match end {
            TryEnd::Taken => return self.accepted(number, arrows),
            TryEnd::NotTaken => return arrows.removal_refused(number),
            TryEnd::Failed(failure) => failure,
        };
        arrows.removal_refused(number);
        self.refuse(&failure, model, cx);
    }
}

fn tried(kind: Kind) -> Tried {
    match kind {
        Kind::Uninstall => Tried::Uninstall,
        Kind::RemoveFromLibrary => Tried::RemoveFromLibrary,
    }
}

pub fn remove_from(
    app: &Entity<AppModel>,
    namespace: &str,
    kind: Kind,
    from: AskedFrom,
    window: &mut Window,
    cx: &mut App,
) -> Option<AskedRemoval> {
    let removal = Removal::new(app.read(cx), namespace, kind, from);
    if is_without_core(app.read(cx)) {
        app.update(cx, |model, cx| {
            refuse_without_core(model, removal.title(model), cx)
        });
        return None;
    }
    let model = app.read(cx);
    let question = removal_question(&model.services.arrows.entries(), &removal.arrow, kind);
    if !question.is_needed() {
        app.update(cx, |model, cx| removal.go(model, cx));
        return None;
    }
    let (on, asked) = (app.clone(), AskedRemoval::default());
    let at_its_turn = move |cx: &mut App| removal.asking(on, cx);
    removal::ask(app, asked.clone(), at_its_turn, window, cx).detach();
    Some(asked)
}

pub fn ask_and_remove(
    app: &Entity<AppModel>,
    at_its_turn: impl FnOnce(&mut App) -> Option<RemovalAsked> + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Task<()> {
    let on = app.clone();
    let asking = move |cx: &mut App| asking_about(on, at_its_turn(cx)?, cx);
    removal::ask(app, AskedRemoval::default(), asking, window, cx)
}

fn asking_about(
    app: Entity<AppModel>,
    asked: RemovalAsked,
    cx: &mut App,
) -> Option<Asking> {
    if is_without_core(app.read(cx)) {
        app.update(cx, |model, cx| {
            let title = tried(asked.kind).failed_line(&asked.detail.name, &model.translator);
            refuse_without_core(model, title, cx);
        });
        return None;
    }
    let model = app.read(cx);
    let arrows = &model.services.arrows;
    let Some(row) = arrows.row_of_card(&asked.detail.namespace) else {
        let gone = &asked.detail.namespace;
        log::warn!("{gone} left the library before it was asked about");
        return None;
    };
    let question = removal_question(&arrows.entries(), &row.namespace, asked.kind);
    let removal = Removal::new(model, &row.namespace, asked.kind, asked.from);
    if arrows.is_being_removed(&removal.arrow) {
        log::info!("{} is being removed already", removal.arrow);
        return None;
    }
    let on_yes = Box::new(move |cx: &mut App| {
        let removal = removal.clone();
        app.update(cx, |model, cx| {
            removal.go_if_still_offered(&asked.detail, model, cx);
        });
    });
    Some(Asking {
        arrow: row.namespace,
        question,
        on_yes,
    })
}

#[cfg(test)]
mod tests;
