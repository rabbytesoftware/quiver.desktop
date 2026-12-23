use quiver_state::domain::ArrowState;
use quiver_state::dto::methods::{ConsentDto, ConsentPermissionDto, MethodDto};

use super::example::read;

const GAME: &str = "github.com/acme/game@stable";

fn internet(
    arrow: &str,
    port: &str,
) -> ConsentPermissionDto {
    ConsentPermissionDto {
        kind: "internet".into(),
        arrow: arrow.into(),
        ports: Some(vec![port.into()]),
    }
}

fn no_consent() -> ConsentDto {
    ConsentDto {
        required: false,
        permissions: Some(vec![]),
    }
}

pub fn game_methods() -> Vec<MethodDto> {
    vec![
        MethodDto {
            name: "install".into(),
            kind: "lifecycle".into(),
            available_in: None,
            consent: no_consent(),
        },
        MethodDto {
            name: "execute".into(),
            kind: "lifecycle".into(),
            available_in: None,
            consent: ConsentDto {
                required: true,
                permissions: Some(vec![internet(GAME, "GAME_PORT")]),
            },
        },
        MethodDto {
            name: "backup".into(),
            kind: "custom".into(),
            available_in: Some(vec![ArrowState::Running]),
            consent: no_consent(),
        },
    ]
}

#[test]
fn methods_and_their_consent_read_in_order() {
    assert_eq!(read::<Vec<MethodDto>>("arrow_methods.json"), game_methods());
    assert_eq!(
        read::<ConsentPermissionDto>("consent_permission.json"),
        internet(GAME, "GAME_PORT")
    );
    assert_eq!(
        read::<ConsentDto>("consent_with_service.json"),
        ConsentDto {
            required: true,
            permissions: Some(vec![
                internet("github.com/acme/shop@stable", "SHOP_PORT"),
                internet("github.com/acme/database@stable", "DATABASE_PORT"),
            ]),
        }
    );
}
