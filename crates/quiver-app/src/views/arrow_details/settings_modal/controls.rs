use gpui::{AnyElement, App};
use quiver_ui::{
    IconButton, IconButtonLook, IconName, Input, NumberField, Select, SelectLook, SelectOption,
    Switch,
};

use super::*;

const FIELD_WIDTH: f32 = 160.0;
const HINT_GAP: f32 = 4.0;
const HINT_TEXT: f32 = 11.0;
const REVEAL_GAP: f32 = 6.0;

impl SettingsModal {
    pub(super) fn control(
        &self,
        variable: &ArrowVariable,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shown = shown_value(variable, &self.values.read(cx).values);
        match field_kind(variable) {
            FieldKind::Switch => self.switch(variable, &shown),
            FieldKind::Select(options) => self.select(variable, &shown, &options),
            FieldKind::Number { min, max } => self.number(variable, &shown, (min, max), cx),
            FieldKind::Text => self.text(variable, &shown, None),
            FieldKind::Secret => {
                let reveal = self.reveal(variable, cx);
                self.text(variable, &shown, reveal)
            }
        }
    }

    fn switch(
        &self,
        variable: &ArrowVariable,
        shown: &str,
    ) -> AnyElement {
        let (id, is_on) = (id_of(variable), shown == "true");
        let set = self.setter(variable);
        let state = match is_on {
            true => "checked",
            false => "",
        };
        div()
            .relative()
            .child(
                Switch::new(SharedString::from(id.clone()))
                    .checked(is_on)
                    .on_change(move |checked, _, cx| set(checked.to_string(), cx)),
            )
            .child(probe(id, Kind::Switch, variable.name.clone(), true, state))
            .into_any_element()
    }

    fn select(
        &self,
        variable: &ArrowVariable,
        shown: &str,
        options: &[String],
    ) -> AnyElement {
        let set = self.setter(variable);
        let offered = options
            .iter()
            .map(|option| SelectOption::new(option.clone(), option.clone()));
        div()
            .relative()
            .child(
                Select::new(SharedString::from(id_of(variable)))
                    .look(SelectLook::Dialog)
                    .options(offered.collect())
                    .value(Some(shown.to_owned().into()))
                    .invalid(validate(variable, shown).is_some())
                    .on_change(move |value, _, cx| set(value.to_string(), cx)),
            )
            .child(reported(variable, Kind::Select, shown))
            .into_any_element()
    }

    fn number(
        &self,
        variable: &ArrowVariable,
        shown: &str,
        (min, max): (Option<f64>, Option<f64>),
        cx: &App,
    ) -> AnyElement {
        let set = self.setter(variable);
        let mut field = NumberField::new(SharedString::from(id_of(variable)))
            .value(shown.trim().parse::<f64>().ok())
            .on_change(move |value, _, cx| {
                set(value.map(format_number).unwrap_or_default(), cx);
            });
        if let Some((min, max)) = min.zip(max) {
            field = field.range(min, max);
        }
        let muted = cx.quiver().palette.muted_foreground;
        let hint = range_hint(min, max)
            .map(|hint| div().text_size(px(HINT_TEXT)).text_color(muted).child(hint));
        div()
            .relative()
            .flex()
            .flex_col()
            .items_end()
            .gap(px(HINT_GAP))
            .child(field)
            .children(hint)
            .child(reported(variable, Kind::Input, shown))
            .into_any_element()
    }

    fn text(
        &self,
        variable: &ArrowVariable,
        shown: &str,
        reveal: Option<IconButton>,
    ) -> AnyElement {
        let Some(state) = self.inputs.get(&variable.name) else {
            return div().into_any_element();
        };
        let input = Input::new(SharedString::from(id_of(variable)), state)
            .invalid(validate(variable, shown).is_some());
        div()
            .relative()
            .flex()
            .items_center()
            .gap(px(REVEAL_GAP))
            .child(div().w(px(FIELD_WIDTH)).child(input))
            .children(reveal)
            .child(reported(variable, Kind::Input, shown))
            .into_any_element()
    }

    fn reveal(
        &self,
        variable: &ArrowVariable,
        cx: &mut Context<Self>,
    ) -> Option<IconButton> {
        let state = self.inputs.get(&variable.name)?.clone();
        let name = variable.name.clone();
        let icon = match self.revealed.contains(&name) {
            true => IconName::EyeSlash,
            false => IconName::Eye,
        };
        let button = IconButton::new(
            SharedString::from(format!("{}.reveal", id_of(variable))),
            icon,
        )
        .look(IconButtonLook::Dialog)
        .on_click(cx.listener(move |modal, _, window, cx| {
            let was_revealed = modal.revealed.remove(&name);
            if !was_revealed {
                modal.revealed.insert(name.clone());
            }
            state.update(cx, |state, cx| state.set_masked(was_revealed, window, cx));
            cx.notify();
        }));
        Some(button)
    }

    fn setter(
        &self,
        variable: &ArrowVariable,
    ) -> impl Fn(String, &mut App) + 'static {
        let (values, name) = (self.values.clone(), variable.name.clone());
        move |value, cx| Self::set(&values, &name, value, cx)
    }
}

fn id_of(variable: &ArrowVariable) -> String {
    format!("arrow.settings.{}", variable.name.to_lowercase())
}

fn reported(
    variable: &ArrowVariable,
    kind: Kind,
    shown: &str,
) -> impl IntoElement {
    let value = format!("value={shown}");
    probe(id_of(variable), kind, variable.name.clone(), true, value)
}
