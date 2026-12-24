mod words;

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, App, Context, Entity, IntoElement, Render, Window};
use quiver_state::extensions::RemovalQuestion;
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::Params;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    ActiveQuiver, Button, ButtonTone, Dialog, DialogFooter, DialogHeader, DialogPanel, DialogTitle,
};

use crate::bridge::follow_store;
use crate::model::AppModel;
use words::Words;

pub const REMOVAL_MODAL: &str = "removal";
pub const CONFIRM: &str = "removal.confirm";
const CANCEL: &str = "removal.cancel";
const NAMES: &str = ", ";

type OnYes = Rc<dyn Fn(&mut App)>;

struct RemovalDialog {
    app: Entity<AppModel>,
    host: String,
    question: RemovalQuestion,
    on_yes: OnYes,
}

pub fn open(
    model: &mut AppModel,
    question: RemovalQuestion,
    on_yes: impl Fn(&mut App) + 'static,
    cx: &mut Context<AppModel>,
) {
    let app = cx.entity();
    let host = model.services.host.clone();
    let dialog = cx.new(|cx| {
        follow_store(cx, host.store(), RemovalDialog::close_on_another_host);
        RemovalDialog {
            app,
            host: host.id(),
            question,
            on_yes: Rc::new(on_yes),
        }
    });
    model.open_modal(REMOVAL_MODAL, dialog.into(), cx);
}

fn close(
    app: &Entity<AppModel>,
    cx: &mut App,
) {
    app.update(cx, |model, cx| model.close_modal(REMOVAL_MODAL, cx));
}

impl RemovalDialog {
    fn close_on_another_host(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if self.app.read(cx).services.host.id() != self.host {
            close(&self.app, cx);
        }
    }

    fn cancel_button(
        &self,
        label: String,
    ) -> Button {
        let app = self.app.clone();
        Button::new(CANCEL)
            .label(label.clone())
            .on_click(move |_, _, cx| close(&app, cx))
            .child(probe(CANCEL, Kind::Button, label, true, ""))
    }

    fn confirm_button(
        &self,
        label: String,
    ) -> Button {
        let (app, on_yes) = (self.app.clone(), self.on_yes.clone());
        Button::new(CONFIRM)
            .tone(ButtonTone::Destructive)
            .label(label.clone())
            .on_click(move |_, _, cx| {
                close(&app, cx);
                on_yes(cx);
            })
            .child(probe(CONFIRM, Kind::Button, label, true, ""))
    }
}

impl Render for RemovalDialog {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tr = self.app.read(cx).translator;
        let words = Words::of(self.question.removal);
        let arrow = Params::new().with("name", self.question.arrow.as_str());
        let title = tr.t_with(words.title, &arrow);
        let names = self.question.extensions.join(NAMES);
        let extensions = Params::new().with("extensions", names);
        let muted = cx.quiver().palette.muted_foreground;
        let named = div()
            .text_color(muted)
            .child(tr.t_with(words.extensions, &extensions));
        let app = self.app.clone();
        Dialog::new(REMOVAL_MODAL)
            .open(true)
            .on_dismiss(move |_, cx| close(&app, cx))
            .child(DialogHeader::new().child(DialogTitle::new(title.clone())))
            .child(DialogPanel::new().child(named))
            .child(
                DialogFooter::new()
                    .child(self.cancel_button(tr.t(keys::CANCEL)))
                    .child(self.confirm_button(tr.t(words.confirm))),
            )
            .child(probe(REMOVAL_MODAL, Kind::Dialog, title, true, ""))
    }
}

#[cfg(test)]
mod tests;
