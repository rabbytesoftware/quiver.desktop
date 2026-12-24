use crate::domain::ArrowDetail;
use crate::namespace::bare_namespace;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hero {
    pub name: String,
    pub address: String,
    pub description: String,
    pub icon: Option<String>,
    pub banner: Option<String>,
}

fn address_of(detail: &ArrowDetail) -> String {
    if detail.resolved_ref.is_empty() {
        return detail.namespace.clone();
    }
    let bare = bare_namespace(&detail.namespace);
    format!("{bare}@{}", detail.resolved_ref)
}

impl Hero {
    pub fn of(detail: &ArrowDetail) -> Self {
        let shown = |url: &Option<String>| url.clone().filter(|url| !url.is_empty());
        Self {
            name: detail.name.clone(),
            address: address_of(detail),
            description: detail.description.clone(),
            icon: shown(&detail.media.icon),
            banner: shown(&detail.media.banner),
        }
    }
}
