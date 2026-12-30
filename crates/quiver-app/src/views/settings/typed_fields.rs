mod typed_field;

use std::collections::HashMap;

use gpui::prelude::*;
use gpui::{App, Context, Div, Focusable, SharedString, Window};
use quiver_state::settings::{TypedSetting, TypedValue};
use quiver_ui::inspect::Kind;
use quiver_ui::{Input, InputEvent, InputLook, InputState};

use super::rows::reported;
use super::SettingsView;
use typed_field::TypedField;

#[derive(Default)]
pub(super) struct TypedFields {
    by_id: HashMap<&'static str, TypedField>,
}

impl TypedFields {
    pub fn field(
        &self,
        setting: TypedSetting,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        window: &Window,
        cx: &App,
    ) -> Option<Div> {
        let field = self.by_id.get(setting.id())?;
        let id = id.into();
        let input = Input::new(id.clone(), &field.input)
            .look(InputLook::Setting)
            .invalid(field.held.is_refused);
        let is_focused = field.input.focus_handle(cx).is_focused(window);
        let state = match is_focused {
            true => format!("value={} [focused]", field.held.text),
            false => format!("value={}", field.held.text),
        };
        Some(reported(input, id, Kind::Input, label, state))
    }

    #[cfg(test)]
    pub fn typed(
        &self,
        id: &str,
        cx: &App,
    ) -> String {
        self.by_id[id].input.read(cx).value().to_string()
    }
}

impl SettingsView {
    pub(super) fn follow_typed(
        &mut self,
        typed: &[TypedValue],
        is_answered: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if typed.is_empty() {
            self.fields.by_id.clear();
        }
        for value in typed {
            let id = value.setting.id();
            match self.fields.by_id.get_mut(id) {
                Some(field) => field.follow(value, is_answered, window, cx),
                None => {
                    let field = Self::typed_field(value, window, cx);
                    self.fields.by_id.insert(id, field);
                }
            }
        }
    }

    fn typed_field(
        value: &TypedValue,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> TypedField {
        let text = value.text.clone();
        let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
        let id = value.setting.id();
        let hearing = cx.subscribe_in(&input, window, move |view, _, event, window, cx| {
            if matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. }) {
                view.send_typed(id, window, cx);
            }
        });
        TypedField::new(value.clone(), input, hearing)
    }

    fn send_typed(
        &mut self,
        id: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(field) = self.fields.by_id.get_mut(id) else {
            return;
        };
        let Some(typed) = field.unsent(cx) else {
            return;
        };
        let Some(patch) = field.held.setting.patch(&typed) else {
            return field.show_held(window, cx);
        };
        field.begin_send(typed);
        self.core.update(cx, |core, cx| core.patch(patch, cx));
    }

    pub(super) fn send_what_is_left(
        &mut self,
        cx: &mut App,
    ) {
        let left = self.fields.by_id.values().filter_map(|field| {
            let typed = field.unsent(cx)?;
            field.held.setting.patch(&typed)
        });
        for patch in left.collect::<Vec<_>>() {
            self.core.update(cx, |core, cx| core.patch(patch, cx));
        }
    }
}
