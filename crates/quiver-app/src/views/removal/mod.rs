mod alert;
mod asked_removal;
mod words;

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, Context, Entity, IntoElement, Render, WeakEntity, Window};
use quiver_state::extensions::RemovalQuestion;
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::Params;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    ask_first, ActiveQuiver, Button, ButtonTone, Dialog, DialogFooter, DialogHeader, DialogPanel,
    DialogTitle,
};

use crate::model::AppModel;
pub use asked_removal::AskedRemoval;
use words::Words;

pub const REMOVAL_MODAL: &str = "removal";
pub const CONFIRM: &str = "removal.confirm";
const CANCEL: &str = "removal.cancel";
const NAMES: &str = ", ";
const BETWEEN_LINES: f32 = 8.0;

type OnYes = Rc<dyn Fn(&mut App)>;

pub struct RemovalDialog {
    app: Entity<AppModel>,
    question: RemovalQuestion,
    on_yes: OnYes,
}

pub fn ask(
    app: &Entity<AppModel>,
    question: RemovalQuestion,
    on_yes: impl Fn(&mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Option<AskedRemoval> {
    if question.extensions.is_empty() {
        let request = alert::alert(&question, &app.read(cx).translator);
        let asked = ask_first(request, move |_, cx| on_yes(cx), window, cx);
        return asked.map(AskedRemoval::Alert);
    }
    let dialog = app.update(cx, |model, cx| open(model, question, on_yes, cx));
    Some(AskedRemoval::Dialog(dialog))
}

fn open(
    model: &mut AppModel,
    question: RemovalQuestion,
    on_yes: impl Fn(&mut App) + 'static,
    cx: &mut Context<AppModel>,
) -> WeakEntity<RemovalDialog> {
    let app = cx.entity();
    let dialog = cx.new(|_| RemovalDialog {
        app,
        question,
        on_yes: Rc::new(on_yes),
    });
    let asked = dialog.downgrade();
    model.open_modal_of_this_host(REMOVAL_MODAL, dialog.into(), cx);
    asked
}

fn close(
    app: &Entity<AppModel>,
    cx: &mut App,
) {
    app.update(cx, |model, cx| model.close_modal(REMOVAL_MODAL, cx));
}

impl RemovalDialog {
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
        let named = Params::new().with("extensions", names);
        let extensions = tr.t_with(words.extensions, &named);
        let deletes = words.deletes.map(|line| tr.t(line));
        let said = div()
            .flex()
            .flex_col()
            .gap(px(BETWEEN_LINES))
            .text_color(cx.quiver().palette.muted_foreground)
            .children(deletes)
            .child(extensions);
        let app = self.app.clone();
        Dialog::new(REMOVAL_MODAL)
            .open(true)
            .on_dismiss(move |_, cx| close(&app, cx))
            .child(DialogHeader::new().child(DialogTitle::new(title.clone())))
            .child(DialogPanel::new().child(said))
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
