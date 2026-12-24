use super::{ConsentDto, ConsentPermissionDto, MethodDto};
use crate::domain::{Consent, ConsentPermission, MethodKind, OfferedMethod};

fn to_consent_permission(dto: ConsentPermissionDto) -> ConsentPermission {
    ConsentPermission {
        kind: dto.kind,
        arrow: dto.arrow,
        ports: dto.ports.unwrap_or_default(),
    }
}

fn to_consent(dto: ConsentDto) -> Consent {
    Consent {
        required: dto.required,
        permissions: dto
            .permissions
            .unwrap_or_default()
            .into_iter()
            .map(to_consent_permission)
            .collect(),
    }
}

fn to_offered_method(dto: MethodDto) -> Option<OfferedMethod> {
    let Some(kind) = MethodKind::parse(&dto.kind) else {
        log::warn!("methods: {} is of the unknown kind {}", dto.name, dto.kind);
        return None;
    };
    Some(OfferedMethod {
        name: dto.name,
        kind,
        available_in: dto.available_in.unwrap_or_default(),
        consent: to_consent(dto.consent),
    })
}

pub fn to_offered_methods(dtos: Vec<MethodDto>) -> Vec<OfferedMethod> {
    dtos.into_iter().filter_map(to_offered_method).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::domain::ArrowState;

    #[test]
    fn methods_keep_the_order_and_the_permissions_of_the_contract() {
        let permission =
            json!({"type": "internet", "arrow": "github.com/a/db@stable", "ports": ["DB"]});
        let wire = json!([
            {"name": "execute", "kind": "lifecycle",
             "consent": {"required": true, "permissions": [permission]}},
            {"name": "zip", "kind": "custom", "available_in": ["ready", "running"],
             "consent": {"required": false, "permissions": null}},
            {"name": "odd", "kind": "scheduled", "consent": {"required": false}}
        ]);
        assert_eq!(
            to_offered_methods(serde_json::from_value(wire).unwrap()),
            vec![
                OfferedMethod {
                    name: "execute".into(),
                    kind: MethodKind::Lifecycle,
                    available_in: vec![],
                    consent: Consent {
                        required: true,
                        permissions: vec![ConsentPermission {
                            kind: "internet".into(),
                            arrow: "github.com/a/db@stable".into(),
                            ports: vec!["DB".into()],
                        }],
                    },
                },
                OfferedMethod {
                    name: "zip".into(),
                    kind: MethodKind::Custom,
                    available_in: vec![ArrowState::Ready, ArrowState::Running],
                    consent: Consent::default(),
                },
            ]
        );
    }
}
