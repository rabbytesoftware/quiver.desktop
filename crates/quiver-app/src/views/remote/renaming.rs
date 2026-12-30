use gpui::prelude::*;
use gpui::{App, Context, Entity, Focusable, Render, Subscription, WeakEntity, Window};
use quiver_state::i18n::en::remote as keys;
use quiver_state::remote::{ConnectionOutcome, HostRow};
use quiver_ui::{
    Dialog, DialogFooter, DialogHeader, DialogPanel, DialogTitle, Input, InputEvent, InputState,
};

use super::labelled::labelled;
use super::plain_button::plain_button;
use crate::model::{close_modal, open_modal, AppModel};

const RENAMING: &str = "remote.rename";
const NAME: &str = "remote.rename.name";
const CANCEL: &str = "remote.rename.cancel";
const SAVE: &str = "remote.rename.save";
const WIDTH: f32 = 384.0;

pub(super) fn open_renaming(
    app: &Entity<AppModel>,
    host: &HostRow,
    window: &mut Window,
    cx: &mut App,
) {
    let dialog = cx.new(|cx| Renaming::new(app.clone(), host, window, cx));
    cx.defer(move |cx| open_modal(cx, RENAMING, dialog.into()));
}

struct Renaming {
    app: Entity<AppModel>,
    host: String,
    name: Entity<InputState>,
    is_saving: bool,
    _typing: Subscription,
}

impl Renaming {
    fn new(
        app: Entity<AppModel>,
        host: &HostRow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let name = host.name.clone();
        let name = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let typing = cx.subscribe(&name, |dialog, _, event, cx| match event {
            InputEvent::PressEnter { .. } => dialog.save(cx),
            InputEvent::Change => cx.notify(),
            InputEvent::Focus | InputEvent::Blur => {}
        });
        Self {
            app,
            host: host.id.clone(),
            name,
            is_saving: false,
            _typing: typing,
        }
    }

    fn wanted(
        &self,
        cx: &App,
    ) -> Option<String> {
        let name = self.name.read(cx).value().trim().to_owned();
        (!name.is_empty() && !self.is_saving).then_some(name)
    }

    fn save(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let Some(name) = self.wanted(cx) else {
            return;
        };
        self.is_saving = true;
        let (host, dialog) = (self.host.clone(), cx.weak_entity());
        let on_end = move |outcome: &ConnectionOutcome, cx: &mut App| ended(&dialog, outcome, cx);
        self.app
            .update(cx, |app, cx| app.rename_host(host, name, on_end, cx));
        cx.notify();
    }
}

fn ended(
    dialog: &WeakEntity<Renaming>,
    outcome: &ConnectionOutcome,
    cx: &mut App,
) {
    let is_open = dialog.update(cx, |dialog, cx| {
        dialog.is_saving = false;
        cx.notify();
    });
    if is_open.is_ok() && outcome.closes_dialog() {
        close_modal(cx, RENAMING);
    }
}

impl Render for Renaming {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tr = self.app.read(cx).translator;
        let input = Input::new(NAME, &self.name);
        let label = tr.t(keys::RENAME_LABEL);
        let name = labelled(NAME, label, input, &self.name, window, cx);
        let dialog = cx.entity();
        let save = move |_: &mut Window, cx: &mut App| {
            dialog.update(cx, |dialog, cx| dialog.save(cx));
        };
        let can_save = self.wanted(cx).is_some();
        let cancel = |_: &mut Window, cx: &mut App| close_modal(cx, RENAMING);
        Dialog::new(RENAMING)
            .open(true)
            .width(WIDTH)
            .on_dismiss(cancel)
            .first_focus(&self.name.focus_handle(cx))
            .child(DialogHeader::new().child(DialogTitle::new(tr.t(keys::RENAME_TITLE))))
            .child(DialogPanel::new().child(name))
            .child(
                DialogFooter::new()
                    .child(plain_button(
                        CANCEL,
                        tr.t(keys::RENAME_CANCEL),
                        true,
                        cancel,
                    ))
                    .child(plain_button(
                        SAVE,
                        tr.t(keys::RENAME_SUBMIT),
                        can_save,
                        save,
                    )),
            )
    }
}
