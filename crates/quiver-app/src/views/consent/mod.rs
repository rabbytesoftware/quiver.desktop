mod permission_list;

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{App, Context, Entity, IntoElement, Render, Window};
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::consent::ConsentQuestion;
use quiver_state::i18n::en::arrow_page::consent as keys;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    Button, ButtonVariant, Dialog, DialogFooter, DialogHeader, DialogPanel, DialogTitle,
};

use crate::bridge::follow_store;
use crate::model::AppModel;

pub type OnYes = Rc<dyn Fn(StartRequest, &mut App)>;

pub const CONSENT_MODAL: &str = "consent";
pub const CONFIRM: &str = "consent.confirm";
const CANCEL: &str = "consent.cancel";

struct ConsentDialog {
    app: Entity<AppModel>,
    request: StartRequest,
    question: ConsentQuestion,
    on_yes: OnYes,
}

pub fn open(
    model: &mut AppModel,
    request: StartRequest,
    question: ConsentQuestion,
    on_yes: OnYes,
    cx: &mut Context<AppModel>,
) {
    let app = cx.entity();
    let host = model.services.host.clone();
    let asked_on = request.host.clone();
    let dialog = cx.new(|cx| {
        follow_store(cx, host.store(), ConsentDialog::close_on_another_host);
        ConsentDialog {
            app,
            request,
            question,
            on_yes,
        }
    });
    if host.id() != asked_on {
        return;
    }
    model.open_modal(CONSENT_MODAL, dialog.into(), cx);
}

fn close(
    app: &Entity<AppModel>,
    cx: &mut App,
) {
    app.update(cx, |model, cx| model.close_modal(CONSENT_MODAL, cx));
}

fn button(
    id: &'static str,
    label: String,
    variant: ButtonVariant,
    on_click: impl Fn(&mut App) + 'static,
) -> impl IntoElement {
    Button::new(id)
        .variant(variant)
        .label(label.clone())
        .on_click(move |_, _, cx| on_click(cx))
        .child(probe(id, Kind::Button, label, true, ""))
}

impl ConsentDialog {
    fn close_on_another_host(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if self.app.read(cx).services.host.id() != self.request.host {
            close(&self.app, cx);
        }
    }

    fn allowed_request(&self) -> StartRequest {
        StartRequest {
            allowed: self.question.permissions.clone(),
            ..self.request.clone()
        }
    }

    fn cancel_button(
        &self,
        label: String,
    ) -> impl IntoElement {
        let app = self.app.clone();
        button(CANCEL, label, ButtonVariant::Outline, move |cx| {
            close(&app, cx);
        })
    }

    fn confirm_button(
        &self,
        label: String,
    ) -> impl IntoElement {
        let (app, request) = (self.app.clone(), self.allowed_request());
        let on_yes = self.on_yes.clone();
        button(CONFIRM, label, ButtonVariant::Default, move |cx| {
            close(&app, cx);
            on_yes(request.clone(), cx);
        })
    }
}

impl Render for ConsentDialog {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tr = self.app.read(cx).translator;
        let title = self.question.title(&tr);
        let app = self.app.clone();
        Dialog::new(CONSENT_MODAL)
            .open(true)
            .on_dismiss(move |_, cx| close(&app, cx))
            .child(DialogHeader::new().child(DialogTitle::new().child(title.clone())))
            .child(DialogPanel::new().child(permission_list::permission_list(
                &self.question.groups,
                &tr,
                cx,
            )))
            .child(
                DialogFooter::new()
                    .child(self.cancel_button(tr.t(keys::CANCEL)))
                    .child(self.confirm_button(self.question.action.label(&tr))),
            )
            .child(probe(CONSENT_MODAL, Kind::Dialog, title, true, ""))
    }
}

#[cfg(test)]
mod tests;
