use quiver_state::domain::ArrowState;
use quiver_state::dto::methods::{ConsentDto, ConsentPermissionDto, MethodDto};

use super::example::{assert_reads, strings, Check};

const GAME: &str = "github.com/acme/game@stable";

pub const CHECKS: &[Check] = &[
    ("arrow_methods.json", |example| {
        assert_reads(example, game_methods());
    }),
    ("consent_permission.json", |example| {
        assert_reads(example, internet(GAME, "GAME_PORT"));
    }),
    ("consent_with_service.json", |example| {
        assert_reads(example, shop_and_its_database());
    }),
];

fn internet(
    arrow: &str,
    port: &str,
) -> ConsentPermissionDto {
    ConsentPermissionDto {
        kind: "internet".into(),
        arrow: arrow.into(),
        ports: strings([port]),
    }
}

fn shop_and_its_database() -> ConsentDto {
    ConsentDto {
        required: true,
        permissions: Some(vec![
            internet("github.com/acme/shop@stable", "SHOP_PORT"),
            internet("github.com/acme/database@stable", "DATABASE_PORT"),
        ]),
    }
}

pub fn without_consent(name: &str) -> MethodDto {
    MethodDto {
        name: name.into(),
        kind: "lifecycle".into(),
        available_in: None,
        consent: ConsentDto {
            required: false,
            permissions: Some(vec![]),
        },
    }
}

pub fn game_methods() -> Vec<MethodDto> {
    vec![
        without_consent("install"),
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
            kind: "custom".into(),
            available_in: Some(vec![ArrowState::Running]),
            ..without_consent("backup")
        },
    ]
}
