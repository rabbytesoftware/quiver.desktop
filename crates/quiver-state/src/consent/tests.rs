use super::*;
use crate::arrow_details::banner::Action;
use crate::domain::{
    ArrowLifecycle, ArrowMethod, ArrowPort, ArrowStepDefinition, ArrowTarget, PortProtocol,
};
use crate::i18n::Translator;

const GAME: &str = "github.com/acme/game@stable";
const LINUX: &str = "linux/amd64";
const DATABASE: &str = "github.com/acme/database@stable";
const CACHE: &str = "github.com/acme/cache@stable";

fn internet(
    arrow: &str,
    port: &str,
) -> ConsentPermission {
    ConsentPermission {
        kind: INTERNET.into(),
        arrow: arrow.into(),
        ports: vec![port.into()],
    }
}

fn port(
    name: &str,
    protocol: PortProtocol,
) -> ArrowPort {
    ArrowPort {
        name: name.into(),
        protocol,
        default: 1,
        required: true,
    }
}

fn runs(command: &str) -> Vec<ArrowStepDefinition> {
    serde_json::from_value(serde_json::json!([{
        "type": "run", "title": "", "command": command, "elevated": false, "timeout": ""
    }]))
    .unwrap()
}

fn game() -> ArrowDetail {
    let lifecycle = ArrowLifecycle {
        install: runs("write ${QUERY_PORT}"),
        execute: runs("serve ${GAME_PORT} ${OTHER}"),
        stop: runs("ask"),
        ..ArrowLifecycle::default()
    };
    ArrowDetail {
        namespace: GAME.into(),
        name: "Game".into(),
        netbridge: vec![
            port("GAME_PORT", PortProtocol::Udp),
            port("QUERY_PORT", PortProtocol::Tcp),
            port("UNUSED", PortProtocol::Tcp),
        ],
        targets: vec![ArrowTarget {
            platform: LINUX.into(),
            lifecycle,
            methods: vec![ArrowMethod {
                name: "map".into(),
                description: String::new(),
                available_in: vec![],
                steps: runs("map ${GAME_PORT} ${QUERY_PORT}"),
            }],
            ..ArrowTarget::default()
        }],
        ..ArrowDetail::default()
    }
}

#[test]
fn a_method_asks_for_the_ports_its_steps_use() {
    let both = ["GAME_PORT", "QUERY_PORT"].map(String::from).to_vec();
    for (method, asked) in [
        ("install", Some(internet(GAME, "QUERY_PORT"))),
        ("update", Some(internet(GAME, "QUERY_PORT"))),
        ("execute", Some(internet(GAME, "GAME_PORT"))),
        ("stop", None),
        ("uninstall", None),
        (
            "map",
            Some(ConsentPermission {
                ports: both,
                ..internet(GAME, "")
            }),
        ),
        ("unknown", None),
    ] {
        assert_eq!(asked_by(&game(), LINUX, method), asked, "{method}");
    }
}

#[test]
fn an_update_with_steps_of_its_own_asks_only_for_their_ports() {
    let mut detail = game();
    detail.targets[0].lifecycle.update = runs("swap");
    assert_eq!(asked_by(&detail, LINUX, "update"), None);
}

#[test]
fn the_question_names_each_port_under_the_service_it_belongs_to() {
    let detail = game();
    let camera = ConsentPermission {
        kind: "camera".into(),
        arrow: GAME.into(),
        ports: vec![],
    };
    let asked = [
        internet(GAME, "GAME_PORT"),
        internet(DATABASE, "DB"),
        internet(CACHE, "CACHE"),
        camera,
    ];
    let database = ConsentArrow {
        namespace: DATABASE.into(),
        name: "Database".into(),
        ports: vec![port("DB", PortProtocol::Tcp)],
    };
    let question = ConsentQuestion::new(
        &detail,
        &Action::Start,
        &asked,
        asked.to_vec(),
        &[ConsentArrow::of(&detail), database],
    );
    let group = |kind: &str, service: Option<&str>, ports: Vec<ConsentPort>| ConsentGroup {
        kind: kind.into(),
        service: service.map(Into::into),
        ports,
    };
    let named = |name: &str, protocol| {
        vec![ConsentPort {
            name: name.into(),
            protocol,
        }]
    };
    assert_eq!(
        question.groups,
        [
            group(INTERNET, None, named("GAME_PORT", Some(PortProtocol::Udp))),
            group(
                INTERNET,
                Some("Database"),
                named("DB", Some(PortProtocol::Tcp))
            ),
            group(INTERNET, Some("cache"), named("CACHE", None)),
            group("camera", None, vec![]),
        ]
    );
    let tr = Translator::default();
    assert_eq!(question.title(&tr), "Start Game");
    assert_eq!(question.groups[0].heading(&tr), "Open to the internet");
    assert_eq!(question.groups[3].heading(&tr), "camera");
}
