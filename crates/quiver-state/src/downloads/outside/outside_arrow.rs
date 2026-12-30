use crate::domain::ArrowDetail;
use crate::namespace::name_in;
use crate::tile::Marks;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OutsideArrow {
    pub namespace: String,
    pub name: String,
    pub description: String,
    pub icon: Option<String>,
    pub banner: Option<String>,
    pub version: String,
    pub marks: Marks,
}

impl OutsideArrow {
    pub fn of(
        detail: &ArrowDetail,
        platform: Option<&str>,
    ) -> Self {
        let shown = |url: &Option<String>| url.clone().filter(|url| !url.is_empty());
        let name = match detail.name.is_empty() {
            true => name_in(&detail.namespace),
            false => &detail.name,
        };
        Self {
            namespace: detail.namespace.clone(),
            name: name.to_owned(),
            description: detail.description.clone(),
            icon: shown(&detail.media.icon),
            banner: shown(&detail.media.banner),
            version: detail.resolved_ref.clone(),
            marks: Marks::of_detail(detail, platform),
        }
    }
}
