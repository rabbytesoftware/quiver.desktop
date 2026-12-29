use quiver_state::dto::extension::{AcceptedTypeDto, ExtendsDto};

use super::example::{assert_reads, Check};

pub const CHECKS: &[Check] = &[("accepted_types.json", |example| {
    assert_reads(example, crowbar_types());
})];

pub fn accepted_type(
    key: &str,
    label: &str,
    plural: &str,
) -> AcceptedTypeDto {
    AcceptedTypeDto {
        key: key.into(),
        label: label.into(),
        plural: plural.into(),
    }
}

pub fn crowbar_types() -> Vec<AcceptedTypeDto> {
    vec![
        accepted_type("extension", "Extension", "Extensions"),
        accepted_type("theme", "Theme", "Themes"),
    ]
}

pub fn extends_crowbar() -> ExtendsDto {
    ExtendsDto {
        namespace: "github.com/char2cs/crowbar".into(),
        extension_type: "extension".into(),
    }
}
