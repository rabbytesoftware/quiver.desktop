mod typed_value;

use serde_json::Value;

use super::core_options::{option_patch, parse_option, CoreOption, CoreOptionRow, OptionValue};
use super::engine::{parse_port_entry, port_patch};
use super::{EngineModel, PortField, PortRow};
use crate::i18n::Key;

pub use typed_value::TypedValue;

#[derive(Clone, Copy, Debug)]
pub enum TypedSetting {
    Port(PortField),
    Core(&'static CoreOption),
}

impl TypedSetting {
    pub fn id(self) -> &'static str {
        match self {
            Self::Port(field) => field.key(),
            Self::Core(option) => option.id,
        }
    }

    pub fn patch(
        self,
        typed: &str,
    ) -> Option<Value> {
        match self {
            Self::Port(field) => parse_port_entry(typed).map(|port| port_patch(field.key(), port)),
            Self::Core(option) => {
                parse_option(option.kind, typed).map(|value| option_patch(option.path, value))
            }
        }
    }
}

pub fn typed_settings(
    model: &EngineModel,
    options: &[(Key, Vec<CoreOptionRow>)],
) -> Vec<TypedValue> {
    let options = options.iter().flat_map(|(_, rows)| rows);
    let ports = model.ports.iter().map(typed_port);
    ports.chain(options.filter_map(typed_option)).collect()
}

fn typed_port(row: &PortRow) -> TypedValue {
    TypedValue {
        setting: TypedSetting::Port(row.field),
        text: row.value.map(|port| port.to_string()).unwrap_or_default(),
        is_refused: row.problem.is_some(),
    }
}

fn typed_option(row: &CoreOptionRow) -> Option<TypedValue> {
    match &row.value {
        OptionValue::Toggle(_) => None,
        OptionValue::Text(text) => Some(TypedValue {
            setting: TypedSetting::Core(row.option),
            text: text.clone(),
            is_refused: row.problem.is_some(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::settings::core_options::core_option_rows;
    use crate::settings::{build_engine_model, ConfigView, EngineState, Rejection};

    fn typed() -> Vec<TypedValue> {
        let config = json!({
            "netbridge": {"ephemeral_port_start": 7000, "ephemeral_port_end": 7999, "enabled": true},
            "search": {"unmarked": {"min_stars": 3}},
        });
        let state = EngineState {
            view: Some(ConfigView {
                running: config.clone(),
                configured: config.clone(),
                defaults: config,
                restart_required: Vec::new(),
                corrected: Vec::new(),
            }),
            rejected: vec![Rejection {
                key: "netbridge.ephemeral_port_end".into(),
                message: "too low".into(),
            }],
            ..EngineState::default()
        };
        let options = core_option_rows(&state).unwrap();
        typed_settings(&build_engine_model(&state).unwrap(), &options)
    }

    #[test]
    fn the_ports_and_the_numbers_are_typed_and_the_switches_are_not() {
        let typed = typed()
            .into_iter()
            .map(|value| (value.setting.id(), value.text, value.is_refused))
            .collect::<Vec<_>>();
        assert_eq!(
            typed,
            [
                ("ephemeral_port_start", "7000".to_owned(), false),
                ("ephemeral_port_end", "7999".to_owned(), true),
                ("unmarked-min-stars", "3".to_owned(), false),
            ]
        );
    }

    #[test]
    fn what_is_typed_becomes_a_patch_unless_it_is_no_value() {
        let patches = typed()
            .into_iter()
            .map(|value| [value.setting.patch(" 12 "), value.setting.patch("many")])
            .collect::<Vec<_>>();
        assert_eq!(
            patches,
            [
                [
                    Some(json!({"netbridge": {"ephemeral_port_start": 12}})),
                    None
                ],
                [Some(json!({"netbridge": {"ephemeral_port_end": 12}})), None],
                [
                    Some(json!({"search": {"unmarked": {"min_stars": 12}}})),
                    None
                ],
            ]
        );
    }
}
