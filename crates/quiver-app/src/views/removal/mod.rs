mod alert;
mod asked_question;
mod asked_removal;
mod asking;
mod withdrawing;
mod words;

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, Context, Entity, IntoElement, Render, Task, WeakEntity, Window};
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::Params;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    after_alerts, ask_first, has_an_alert, ActiveQuiver, Button, ButtonTone, Dialog, DialogFooter,
    DialogHeader, DialogPanel, DialogTitle,
};
use tokio::sync::OwnedSemaphorePermit;

use crate::model::AppModel;
use asked_question::AskedQuestion;
use withdrawing::withdraw_when_it_leaves;
use words::Words;

pub use asked_removal::AskedRemoval;
pub use asking::Asking;

pub const REMOVAL_MODAL: &str = "removal";
pub const CONFIRM: &str = "removal.confirm";
const CANCEL: &str = "removal.cancel";
const EXTENSIONS: &str = "removal.extensions";
const NAMES: &str = ", ";
const BETWEEN_LINES: f32 = 8.0;

struct RemovalDialog {
    app: Entity<AppModel>,
    asking: Rc<Asking>,
    _turn: OwnedSemaphorePermit,
}

pub fn ask(
    app: &Entity<AppModel>,
    asked: AskedRemoval,
    at_its_turn: impl FnOnce(&mut App) -> Option<Asking> + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Task<()> {
    let turns = app.read(cx).removal_turns.clone();
    let app = app.clone();
    let show = move |turn, window: &mut Window, cx: &mut App| {
        show_once_free(app, asked, at_its_turn, turn, window, cx);
    };
    if let Ok(turn) = turns.clone().try_acquire_owned() {
        show(turn, window, cx);
        return Task::ready(());
    }
    window.spawn(cx, async move |cx| {
        let Ok(turn) = turns.acquire_owned().await else {
            return;
        };
        let shown = cx.update(|window, cx| show(turn, window, cx));
        if shown.is_err() {
            log::debug!("the window closed before the turn of a removal question");
        }
    })
}

fn show_once_free(
    app: Entity<AppModel>,
    asked: AskedRemoval,
    at_its_turn: impl FnOnce(&mut App) -> Option<Asking> + 'static,
    turn: OwnedSemaphorePermit,
    window: &mut Window,
    cx: &mut App,
) {
    if !has_an_alert(window.window_handle().window_id(), cx) {
        return show(&app, &asked, at_its_turn, turn, window, cx);
    }
    after_alerts(window, cx, move |window, cx| {
        show(&app, &asked, at_its_turn, turn, window, cx);
    });
}

fn show(
    app: &Entity<AppModel>,
    asked: &AskedRemoval,
    at_its_turn: impl FnOnce(&mut App) -> Option<Asking>,
    turn: OwnedSemaphorePermit,
    window: &mut Window,
    cx: &mut App,
) {
    if !asked.is_open() {
        return;
    }
    let Some(asking) = at_its_turn(cx) else {
        return asked.turn_to(AskedQuestion::Over);
    };
    let arrow = asking.arrow.clone();
    let question = match asking.question.extensions.is_empty() {
        true => ask_the_system(app, asking, turn, window, cx),
        false => {
            let dialog = app.update(cx, |model, cx| open(model, asking, turn, cx));
            AskedQuestion::Dialog(dialog)
        }
    };
    asked.turn_to(question);
    withdraw_when_it_leaves(app, arrow, asked.clone(), cx);
}

fn ask_the_system(
    app: &Entity<AppModel>,
    asking: Asking,
    turn: OwnedSemaphorePermit,
    window: &mut Window,
    cx: &mut App,
) -> AskedQuestion {
    let request = alert::alert(&asking.question, &app.read(cx).translator);
    let go = move |_: &mut Window, cx: &mut App| {
        (asking.on_yes)(cx);
        drop(turn);
    };
    ask_first(request, go, window, cx).map_or(AskedQuestion::Over, AskedQuestion::Alert)
}

fn open(
    model: &mut AppModel,
    asking: Asking,
    turn: OwnedSemaphorePermit,
    cx: &mut Context<AppModel>,
) -> WeakEntity<RemovalDialog> {
    let app = cx.entity();
    let dialog = cx.new(|_| RemovalDialog {
        app,
        asking: Rc::new(asking),
        _turn: turn,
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
        let (app, asking) = (self.app.clone(), self.asking.clone());
        Button::new(CONFIRM)
            .tone(ButtonTone::Destructive)
            .label(label.clone())
            .on_click(move |_, _, cx| {
                close(&app, cx);
                (asking.on_yes)(cx);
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
        let question = &self.asking.question;
        let words = Words::of(question.removal);
        let arrow = Params::new().with("name", question.arrow.as_str());
        let title = tr.t_with(words.title, &arrow);
        let names = question.extensions.join(NAMES);
        let named = Params::new().with("extensions", names);
        let extensions = tr.t_with(words.extensions, &named);
        let deletes = words.deletes.map(|line| tr.t(line));
        let reported = probe(EXTENSIONS, Kind::Text, extensions.clone(), true, "");
        let said = div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(BETWEEN_LINES))
            .text_color(cx.quiver().palette.muted_foreground)
            .children(deletes.map(quiver_ui::words))
            .child(quiver_ui::words(extensions))
            .child(reported);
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
