mod steps;

use gpui::prelude::*;
use gpui::{App, Context, Entity, Subscription, WeakEntity, Window};
use quiver_state::i18n::en::remote as keys;
use quiver_state::remote::flows::check_address;
use quiver_state::remote::{AddConnectionForm, AddStage, ConnectionOutcome, PairingCode};
use quiver_state::settings::SettingsTab;
use quiver_ui::{InputEvent, InputState};

use crate::bridge::spawn_action;
use crate::model::{close_modal, open_modal, AppModel, Route};

const ADDING: &str = "remote.adding";
const FIELDS: usize = 3;

pub fn open_adding(
    app: &Entity<AppModel>,
    window: &mut Window,
    cx: &mut App,
) {
    let dialog = cx.new(|cx| Adding::new(app.clone(), window, cx));
    let app = app.clone();
    cx.defer(move |cx| {
        let tab = SettingsTab::Remote;
        app.update(cx, |app, cx| app.navigate(Route::Settings { tab }, cx));
        open_modal(cx, ADDING, dialog.into());
    });
}

pub(super) struct Adding {
    app: Entity<AppModel>,
    pub(super) form: AddConnectionForm,
    name: Entity<InputState>,
    url: Entity<InputState>,
    code: Entity<InputState>,
    _typing: [Subscription; FIELDS],
}

impl Adding {
    fn new(
        app: Entity<AppModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let tr = app.read(cx).translator;
        let hints = [keys::ADD_NAME_PLACEHOLDER, keys::ADD_URL_PLACEHOLDER];
        let [name, url] =
            hints.map(|hint| cx.new(|cx| InputState::new(window, cx).placeholder(tr.t(hint))));
        let code = cx.new(|cx| InputState::new(window, cx));
        let typing = [&name, &url, &code].map(|field| cx.subscribe_in(field, window, Self::typed));
        Self {
            app,
            form: AddConnectionForm::default(),
            name,
            url,
            code,
            _typing: typing,
        }
    }

    fn typed(
        &mut self,
        field: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => self.read(field, window, cx),
            InputEvent::PressEnter { .. } => self.go_on(cx),
            InputEvent::Focus | InputEvent::Blur => {}
        }
        cx.notify();
    }

    fn read(
        &mut self,
        field: &Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = field.read(cx).value();
        if *field == self.name {
            return self.form.set_name(&text);
        }
        if *field == self.url {
            self.form.set_url(&text);
            return self.show_code(window, cx);
        }
        self.form.code = PairingCode::typed(&text);
        self.show_code(window, cx);
    }

    fn show_code(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let digits = self.form.code.digits().to_owned();
        self.code.update(cx, |field, cx| {
            if field.value() != digits {
                field.set_value(digits, window, cx);
            }
        });
    }

    fn go_on(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        match self.form.stage {
            AddStage::Details => self.check(cx),
            AddStage::Pairing => self.submit(cx),
        }
        cx.notify();
    }

    fn check(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let Some(url) = self.form.begin_check() else {
            return;
        };
        let app = self.app.read(cx);
        let (backend, handle) = (app.services.backend.clone(), app.handle().clone());
        let work = async move {
            let checked = check_address(backend.as_ref(), &url).await;
            (url, checked)
        };
        spawn_action(
            cx,
            &handle,
            work,
            |dialog: &mut Self, (url, checked), cx| {
                dialog.form.finish_check(&url, checked);
                cx.notify();
            },
        );
    }

    fn submit(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let Some(submission) = self.form.submit() else {
            return;
        };
        let dialog = cx.weak_entity();
        let on_end = move |outcome: &ConnectionOutcome, cx: &mut App| ended(&dialog, outcome, cx);
        self.app
            .update(cx, |app, cx| app.add_host(submission, on_end, cx));
    }

    fn back(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.form.back();
        cx.notify();
    }

    #[cfg(test)]
    pub fn code_shown(
        &self,
        cx: &App,
    ) -> String {
        self.code.read(cx).value().to_string()
    }

    fn first_field(&self) -> &Entity<InputState> {
        match self.form.stage {
            AddStage::Pairing => &self.code,
            AddStage::Details if self.form.name.is_empty() => &self.name,
            AddStage::Details => &self.url,
        }
    }
}

fn ended(
    dialog: &WeakEntity<Adding>,
    outcome: &ConnectionOutcome,
    cx: &mut App,
) {
    let is_open = dialog.update(cx, |dialog, cx| {
        dialog.form.refused();
        cx.notify();
    });
    if is_open.is_ok() && outcome.closes_dialog() {
        close_modal(cx, ADDING);
    }
}
