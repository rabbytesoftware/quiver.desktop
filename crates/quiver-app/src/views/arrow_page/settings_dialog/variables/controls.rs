use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, FontWeight, SharedString};
use quiver_state::arrow_details::variable_form::{range_hint, FieldKind, FormField, SecretState};
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::Key;
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, Input, InputLook, Select, SelectLook, SelectOption, Switch};

use super::{id_of, VariablesSection};
use crate::views::arrow_page::settings_dialog::row_button::RowButton;

const ON: &str = "true";
const BESIDE_A_BUTTON: f32 = 148.0;
const HINT: f32 = 11.0;

fn reported(
    field: &FormField,
    kind: Kind,
) -> impl IntoElement {
    let value = match field.secret {
        Some(_) => String::new(),
        None => format!("value={}", field.value),
    };
    probe(id_of(field), kind, field.variable.name.clone(), true, value)
}

fn framed(
    control: impl IntoElement,
    field: &FormField,
    kind: Kind,
) -> AnyElement {
    div()
        .relative()
        .child(control)
        .child(reported(field, kind))
        .into_any_element()
}

impl VariablesSection {
    pub(super) fn controls(
        &self,
        field: &FormField,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        match &field.kind {
            FieldKind::Switch => vec![self.switch(field, cx)],
            FieldKind::Select(options) => vec![self.select(field, options, cx)],
            FieldKind::Number { min, max } => {
                let hint = range_hint(*min, *max).map(|hint| self.hint(hint, cx));
                let input = self
                    .input(field)
                    .map(|input| framed(input.look(InputLook::RowNumber), field, Kind::Input));
                hint.into_iter().chain(input).collect()
            }
            FieldKind::Text => {
                let input = self.input(field);
                let input = input.map(|input| framed(input, field, Kind::Input));
                input.into_iter().collect()
            }
            FieldKind::Secret => self.secret(field, cx),
        }
    }

    fn setter(
        &self,
        field: &FormField,
        cx: &mut Context<Self>,
    ) -> impl Fn(&str, &mut gpui::App) + 'static {
        let (section, name) = (cx.entity(), field.variable.name.clone());
        move |value, cx| section.update(cx, |section, cx| section.set(&name, value, cx))
    }

    fn switch(
        &self,
        field: &FormField,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let set = self.setter(field, cx);
        let switch = Switch::new(SharedString::from(id_of(field)))
            .checked(field.value == ON)
            .on_change(move |is_on, _, cx| set(&is_on.to_string(), cx));
        framed(switch, field, Kind::Switch)
    }

    fn select(
        &self,
        field: &FormField,
        options: &[String],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let set = self.setter(field, cx);
        let offered = options
            .iter()
            .map(|option| SelectOption::new(option.clone(), option.clone()))
            .collect();
        let select = Select::new(SharedString::from(id_of(field)))
            .look(SelectLook::Dialog)
            .options(offered)
            .value(Some(field.value.clone().into()))
            .invalid(field.error.is_some())
            .on_change(move |value, _, cx| set(&value, cx));
        framed(select, field, Kind::Select)
    }

    fn input(
        &self,
        field: &FormField,
    ) -> Option<Input> {
        let text = self.texts.get(&field.variable.name)?;
        let input = Input::new(SharedString::from(id_of(field)), &text.state)
            .look(InputLook::Row)
            .invalid(field.error.is_some());
        Some(input)
    }

    fn hint(
        &self,
        hint: String,
        cx: &Context<Self>,
    ) -> AnyElement {
        div()
            .font_family(FontFamily::Mono.family())
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(HINT))
            .text_color(cx.quiver().palette.muted_foreground)
            .child(hint)
            .into_any_element()
    }

    fn secret(
        &self,
        field: &FormField,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let button = match field.secret {
            Some(SecretState::Typed) => Some(self.reveal(field, cx)),
            Some(SecretState::Empty) | None => None,
            Some(_) => Some(self.clear(field, cx)),
        };
        let input = self.input(field).map(|input| match button {
            Some(_) => input.w(px(BESIDE_A_BUTTON)),
            None => input,
        });
        let input = input.map(|input| framed(input, field, Kind::Input));
        input.into_iter().chain(button).collect()
    }

    fn beside(
        &self,
        field: &FormField,
        verb: &str,
        label: Key,
        cx: &Context<Self>,
    ) -> quiver_ui::Button {
        let tr = self.arrow.read(cx).app().read(cx).translator;
        let id = format!("{}.{verb}", id_of(field));
        RowButton::BesideAField.drawn(id, tr.t(label), None)
    }

    fn clear(
        &self,
        field: &FormField,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = field.variable.name.clone();
        self.beside(field, "clear", keys::CLEAR, cx)
            .on_click(cx.listener(move |section, _, _, cx| {
                section.draft.clear(&name);
                cx.notify();
            }))
            .into_any_element()
    }

    fn reveal(
        &self,
        field: &FormField,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = field.variable.name.clone();
        let label = match self.revealed.contains(&name) {
            true => keys::HIDE,
            false => keys::REVEAL,
        };
        self.beside(field, "reveal", label, cx)
            .on_click(cx.listener(move |section, _, window, cx| {
                let was_revealed = section.revealed.remove(&name);
                if !was_revealed {
                    section.revealed.insert(name.clone());
                }
                if let Some(text) = section.texts.get(&name) {
                    text.state.update(cx, |state, cx| {
                        state.set_masked(was_revealed, window, cx);
                    });
                }
                cx.notify();
            }))
            .into_any_element()
    }
}
