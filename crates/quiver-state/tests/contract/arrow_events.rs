use quiver_state::dto::arrow::ArrowEventDto;

use super::example::{assert_reads, Check};

pub const CHECKS: &[Check] = &[
    ("arrow_upserted.json", |example| {
        assert_reads(example, upserted());
    }),
    ("arrow_removed.json", |example| {
        assert_reads(example, removed());
    }),
];

fn upserted() -> ArrowEventDto {
    ArrowEventDto {
        event: "upserted".into(),
        namespace: "github.com/char2cs/crowbar@nightly".into(),
        replaces: Some("github.com/char2cs/crowbar@stable".into()),
        stars: Some(1240),
    }
}

fn removed() -> ArrowEventDto {
    ArrowEventDto {
        event: "removed".into(),
        namespace: "github.com/char2cs/crowbar@stable".into(),
        replaces: None,
        stars: None,
    }
}
