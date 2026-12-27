use crate::domain::ArrowDetail;
use crate::namespace::address_of;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hero {
    pub name: String,
    pub address: String,
    pub description: String,
    pub icon: Option<String>,
    pub banner: Option<String>,
}

impl Hero {
    pub fn of(detail: &ArrowDetail) -> Self {
        let shown = |url: &Option<String>| url.clone().filter(|url| !url.is_empty());
        Self {
            name: detail.name.clone(),
            address: address_of(&detail.namespace, &detail.resolved_ref),
            description: detail.description.clone(),
            icon: shown(&detail.media.icon),
            banner: shown(&detail.media.banner),
        }
    }
}
