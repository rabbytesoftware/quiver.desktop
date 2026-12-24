use gpui::prelude::*;
use gpui::{Context, Entity, SharedString, Subscription, Window};
use quiver_state::arrow_details::variable_form::{FieldKind, FormField, SecretState};
use quiver_state::i18n::Translator;
use quiver_ui::{InputEvent, InputState};

use super::VariablesSection;

pub(super) struct TextField {
    pub state: Entity<InputState>,
    placeholder: SharedString,
    _typing: Subscription,
}

impl TextField {
    fn new(
        field: &FormField,
        window: &mut Window,
        cx: &mut Context<VariablesSection>,
    ) -> Self {
        let is_masked = field.secret.is_some();
        let state = cx.new(|cx| InputState::new(window, cx).masked(is_masked));
        let name = field.variable.name.clone();
        let typing = cx.subscribe_in(
            &state,
            window,
            move |section, state, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    let typed = state.read(cx).value();
                    section.typed(&name, &typed, cx);
                }
            },
        );
        Self {
            state,
            placeholder: SharedString::default(),
            _typing: typing,
        }
    }
}

fn wanted_text(
    field: &FormField,
    shown: SharedString,
) -> SharedString {
    match field.secret {
        None => field.value.clone().into(),
        Some(SecretState::Typed) => shown,
        Some(_) => SharedString::default(),
    }
}

impl VariablesSection {
    fn typed(
        &mut self,
        name: &str,
        typed: &str,
        cx: &mut Context<Self>,
    ) {
        let shown = self.draft.fields();
        let field = shown.iter().find(|field| field.variable.name == name);
        let is_known = field.is_some_and(|field| match field.secret {
            Some(state) => state != SecretState::Typed && typed.is_empty(),
            None => field.value == typed,
        });
        if !is_known {
            self.set(name, typed, cx);
        }
    }

    pub(super) fn keep_the_text(
        &mut self,
        field: &FormField,
        tr: &Translator,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(field.kind, FieldKind::Switch | FieldKind::Select(_)) {
            return;
        }
        let text = self
            .texts
            .entry(field.variable.name.clone())
            .or_insert_with(|| TextField::new(field, window, cx));
        let label = field.secret.and_then(SecretState::label);
        let placeholder: SharedString = label.map(|key| tr.t(key)).unwrap_or_default().into();
        let was_revealed =
            field.secret != Some(SecretState::Typed) && self.revealed.remove(&field.variable.name);
        let shown = text.state.read(cx).value();
        let wanted = wanted_text(field, shown.clone());
        let is_new = placeholder != text.placeholder;
        text.placeholder = placeholder.clone();
        text.state.update(cx, |state, cx| {
            if is_new {
                state.set_placeholder(placeholder, window, cx);
            }
            if was_revealed {
                state.set_masked(true, window, cx);
            }
            if wanted != shown {
                state.set_value(wanted, window, cx);
            }
        });
    }
}
