use super::*;
use crate::arrow_details::banner::Action;
use crate::domain::{ArrowPort, Consent, MethodKind, OfferedMethod, PortProtocol, INTERNET};
use crate::i18n::Translator;

const GAME: &str = "github.com/acme/game@stable";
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

fn game(consent: Consent) -> ArrowDetail {
    ArrowDetail {
        namespace: GAME.into(),
        name: "Game".into(),
        netbridge: vec![port("GAME_PORT", PortProtocol::Udp)],
        methods: Some(vec![OfferedMethod {
            name: "execute".into(),
            kind: MethodKind::Lifecycle,
            available_in: vec![],
            consent,
        }]),
        ..ArrowDetail::default()
    }
}

#[test]
fn only_a_method_that_requires_consent_asks() {
    let permissions = vec![internet(GAME, "GAME_PORT")];
    let asking = game(Consent {
        required: true,
        permissions: permissions.clone(),
    });
    assert_eq!(asked_by(&asking, "execute"), permissions);
    assert_eq!(asked_by(&asking, "install"), []);
    let quiet = game(Consent {
        required: false,
        permissions,
    });
    assert_eq!(asked_by(&quiet, "execute"), []);
    let older = ArrowDetail {
        methods: None,
        ..asking
    };
    assert_eq!(asked_by(&older, "execute"), []);
}

#[test]
fn the_question_names_each_port_under_the_service_it_belongs_to() {
    let detail = game(Consent::default());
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
