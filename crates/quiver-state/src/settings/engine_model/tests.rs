use serde_json::{json, Value};

use super::*;
use crate::settings::Level;

fn untouched() -> Value {
    json!({
        "netbridge": {"ephemeral_port_start": 49152, "ephemeral_port_end": 65535},
        "logger": {"enabled": true, "level": "info"},
        "arrows": {"self_update_channel": "stable"},
        "manifold": {"fletcher": {"enabled": false}},
    })
}

fn changed() -> Value {
    json!({
        "netbridge": {"ephemeral_port_start": 49152, "ephemeral_port_end": 60000},
        "logger": {"enabled": false, "level": "debug"},
        "arrows": {"self_update_channel": "nightly"},
        "manifold": {"fletcher": {"enabled": true}},
    })
}

fn state(
    configured: Value,
    running: Value,
) -> EngineState {
    EngineState {
        view: Some(ConfigView {
            running,
            configured,
            defaults: untouched(),
            restart_required: Vec::new(),
            corrected: Vec::new(),
        }),
        ..EngineState::default()
    }
}

fn rejection(
    key: &str,
    message: &str,
) -> Rejection {
    Rejection {
        key: key.into(),
        message: message.into(),
    }
}

fn rejecting(
    key: &str,
    message: &str,
) -> EngineModel {
    let state = EngineState {
        rejected: vec![rejection(key, message)],
        ..state(untouched(), untouched())
    };
    build_engine_model(&state).unwrap()
}

fn untouched_model() -> EngineModel {
    let port = |field, value| PortRow {
        field,
        value: Some(value),
        can_reset: false,
        problem: None,
    };
    EngineModel {
        patch_error: None,
        corrected: None,
        is_restart_required: false,
        ports: [
            port(PortField::Lowest, 49152),
            port(PortField::Highest, 65535),
        ],
        logs: LogsRows {
            is_on_disk: true,
            can_reset_disk: false,
            level: Level::Info,
            can_reset_level: false,
            level_problem: None,
        },
        channel: ChannelRow {
            channel: Some("stable".into()),
            is_pending: false,
            can_reset: false,
            problem: None,
        },
        auto_register: AutoRegisterRow {
            is_on: false,
            can_reset: false,
            note: AutoRegisterNote::Normal,
        },
    }
}

#[test]
fn nothing_shows_before_the_config_is_read() {
    assert_eq!(build_engine_model(&EngineState::default()), None);
}

#[test]
fn an_untouched_config_has_nothing_to_reset() {
    let model = build_engine_model(&state(untouched(), untouched()));
    assert_eq!(model, Some(untouched_model()));
}

#[test]
fn only_what_was_changed_can_be_reset() {
    let model = build_engine_model(&state(changed(), changed())).unwrap();
    let mut wanted = untouched_model();
    wanted.ports[1].value = Some(60000);
    wanted.ports[1].can_reset = true;
    wanted.logs = LogsRows {
        is_on_disk: false,
        can_reset_disk: true,
        level: Level::Debug,
        can_reset_level: true,
        level_problem: None,
    };
    wanted.channel = ChannelRow {
        channel: Some("nightly".into()),
        is_pending: false,
        can_reset: true,
        problem: None,
    };
    wanted.auto_register = AutoRegisterRow {
        is_on: true,
        can_reset: true,
        note: AutoRegisterNote::Normal,
    };
    assert_eq!(model, wanted);
}

#[test]
fn another_name_for_a_level_shows_as_the_level() {
    let mut config = untouched();
    config["logger"]["level"] = json!("fatal");
    let model = build_engine_model(&state(config.clone(), config)).unwrap();
    assert_eq!(model.logs.level, Level::Error);
}

#[test]
fn a_refused_value_says_why_on_its_own_row() {
    let highest = rejecting("netbridge.ephemeral_port_end", "too low");
    assert_eq!(
        highest.ports.map(|port| port.problem),
        [None, Some("too low".into())]
    );
    let level = rejecting("logger.level", "unusable log level");
    assert_eq!(level.logs.level_problem, Some("unusable log level".into()));
    let channel = rejecting("arrows.self_update_channel", "no such channel");
    assert_eq!(channel.channel.problem, Some("no such channel".into()));
}

#[test]
fn auto_register_waits_for_a_restart_unless_it_was_refused() {
    let waiting = state(changed(), untouched());
    let refused = EngineState {
        rejected: vec![rejection("manifold.fletcher.enabled", "unknown setting")],
        ..waiting.clone()
    };
    for (state, note) in [
        (waiting, AutoRegisterNote::Pending),
        (
            refused,
            AutoRegisterNote::Rejected("unknown setting".into()),
        ),
    ] {
        let model = build_engine_model(&state).unwrap();
        assert_eq!(model.auto_register.note, note);
    }
}

#[test]
fn what_core_corrected_and_what_waits_for_a_restart_are_told() {
    let mut state = state(untouched(), untouched());
    let view = state.view.as_mut().unwrap();
    view.restart_required = vec!["netbridge.ephemeral_port_start".into()];
    view.corrected = vec![
        rejection("logger.level", "was trace"),
        rejection("a.b", "x"),
    ];
    let wanted = EngineModel {
        is_restart_required: true,
        corrected: Some("logger.level (was trace), a.b (x)".into()),
        ..untouched_model()
    };
    assert_eq!(build_engine_model(&state), Some(wanted));
}
