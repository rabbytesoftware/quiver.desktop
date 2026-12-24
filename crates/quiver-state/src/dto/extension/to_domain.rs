use super::{AcceptedTypeDto, ExtendsDto};
use crate::domain::{AcceptedType, Extends};

pub fn to_extends(dto: ExtendsDto) -> Extends {
    Extends {
        namespace: dto.namespace,
        extension_type: dto.extension_type,
    }
}

fn to_accepted_type(dto: AcceptedTypeDto) -> AcceptedType {
    AcceptedType {
        key: dto.key,
        label: dto.label,
        plural: dto.plural,
    }
}

pub fn to_accepted_types(dtos: Option<Vec<AcceptedTypeDto>>) -> Vec<AcceptedType> {
    dtos.unwrap_or_default()
        .into_iter()
        .map(to_accepted_type)
        .collect()
}
