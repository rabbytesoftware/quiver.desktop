use gpui::prelude::*;
use gpui::{div, px, App, Context, Div, Entity, Focusable, Hsla, Render, Window};
use quiver_state::i18n::en::remote as keys;
use quiver_state::remote::{AddStage, PAIRING_CODE_LENGTH};
use quiver_ui::{
    words, ActiveQuiver, Button, CodeField, Dialog, DialogFooter, DialogHeader, DialogPanel,
    DialogTitle, Input,
};

use super::{Adding, ADDING};
use crate::model::close_modal;
use crate::views::remote::labelled::labelled;
use crate::views::remote::plain_button::plain_button;

const NAME: &str = "remote.add.name";
const URL: &str = "remote.add.url";
const CODE: &str = "remote.add.code";
const CANCEL: &str = "remote.add.cancel";
const CONTINUE: &str = "remote.add.continue";
const BACK: &str = "remote.add.back";
const SUBMIT: &str = "remote.add.submit";
const WIDTH: f32 = 384.0;
const BETWEEN_FIELDS: f32 = 8.0;
const NOTE: f32 = 12.0;

fn note(
    text: String,
    ink: Hsla,
) -> Div {
    div().text_size(px(NOTE)).text_color(ink).child(words(text))
}

impl Adding {
    fn details(
        &self,
        window: &Window,
        cx: &App,
    ) -> Div {
        let tr = self.app.read(cx).translator;
        let problem = self.form.problem.as_ref();
        let name = Input::new(NAME, &self.name);
        let url = Input::new(URL, &self.url).invalid(problem.is_some());
        let name = labelled(
            NAME,
            tr.t(keys::ADD_NAME_LABEL),
            name,
            &self.name,
            window,
            cx,
        );
        let url = labelled(URL, tr.t(keys::ADD_URL_LABEL), url, &self.url, window, cx);
        let ink = cx.quiver().palette.destructive;
        let problem = problem.map(|problem| note(problem.text(&tr), ink));
        div()
            .flex()
            .flex_col()
            .gap(px(BETWEEN_FIELDS))
            .child(name)
            .child(url.children(problem))
    }

    fn pairing(
        &self,
        window: &Window,
        cx: &App,
    ) -> Div {
        let tr = self.app.read(cx).translator;
        let code = CodeField::new(CODE, &self.code, PAIRING_CODE_LENGTH);
        let hint = note(
            tr.t(keys::ADD_CODE_HINT),
            cx.quiver().palette.muted_foreground,
        );
        let label = tr.t(keys::ADD_CODE_LABEL);
        labelled(CODE, label, code, &self.code, window, cx).child(hint)
    }

    fn buttons(
        &self,
        cx: &Context<Self>,
    ) -> [Button; 2] {
        let tr = self.app.read(cx).translator;
        let (dialog, form) = (cx.entity(), &self.form);
        let go_on = going_on(&dialog);
        match form.stage {
            AddStage::Details => {
                let label = match form.is_checking() {
                    true => keys::ADD_CHECKING,
                    false => keys::ADD_CONTINUE,
                };
                let cancel = |_: &mut Window, cx: &mut App| close_modal(cx, ADDING);
                [
                    plain_button(CANCEL, tr.t(keys::ADD_CANCEL), true, cancel),
                    plain_button(CONTINUE, tr.t(label), form.can_continue(), go_on),
                ]
            }
            AddStage::Pairing => {
                let label = match form.is_adding() {
                    true => keys::ADD_SUBMITTING,
                    false => keys::ADD_SUBMIT,
                };
                let back = move |_: &mut Window, cx: &mut App| {
                    dialog.update(cx, |dialog, cx| dialog.back(cx));
                };
                [
                    plain_button(BACK, tr.t(keys::ADD_BACK), !form.is_adding(), back),
                    plain_button(SUBMIT, tr.t(label), form.can_submit(), go_on),
                ]
            }
        }
    }
}

fn going_on(dialog: &Entity<Adding>) -> impl Fn(&mut Window, &mut App) + 'static {
    let dialog = dialog.clone();
    move |_, cx| dialog.update(cx, |dialog, cx| dialog.go_on(cx))
}

impl Render for Adding {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let title = self.app.read(cx).t(keys::ADD_TITLE);
        let step = match self.form.stage {
            AddStage::Details => self.details(window, cx),
            AddStage::Pairing => self.pairing(window, cx),
        };
        Dialog::new(ADDING)
            .open(true)
            .width(WIDTH)
            .on_dismiss(|_, cx| close_modal(cx, ADDING))
            .first_focus(&self.first_field().focus_handle(cx))
            .child(DialogHeader::new().child(DialogTitle::new(title)))
            .child(DialogPanel::new().child(step))
            .child(DialogFooter::new().children(self.buttons(cx)))
    }
}
