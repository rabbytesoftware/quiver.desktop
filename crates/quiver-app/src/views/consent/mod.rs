mod permission_list;

use gpui::prelude::*;
use gpui::{App, Context, Entity, IntoElement, Render, Window};
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::consent::ConsentQuestion;
use quiver_state::i18n::en::arrow_page::consent as keys;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    Button, ButtonVariant, Dialog, DialogFooter, DialogHeader, DialogPanel, DialogTitle,
};

use crate::model::AppModel;
use crate::views::starting;

pub const CONSENT_MODAL: &str = "consent";
const CONFIRM: &str = "consent-confirm";
const CANCEL: &str = "consent-cancel";

struct ConsentDialog {
    app: Entity<AppModel>,
    request: StartRequest,
    question: ConsentQuestion,
}

pub fn open(
    model: &mut AppModel,
    request: StartRequest,
    question: ConsentQuestion,
    cx: &mut Context<AppModel>,
) {
    let app = cx.entity();
    let dialog = cx.new(|_| ConsentDialog {
        app,
        request,
        question,
    });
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
        button(CONFIRM, label, ButtonVariant::Default, move |cx| {
            close(&app, cx);
            starting::start(&app, request.clone(), cx);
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
