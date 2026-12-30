mod collection_arrow;
mod collection_detail;
mod collection_list_item;
mod collection_media;

pub use collection_arrow::CollectionArrow;
pub use collection_detail::CollectionDetail;
pub use collection_list_item::CollectionListItem;
pub use collection_media::CollectionMedia;

pub fn collection_arrow_route(arrow: &CollectionArrow) -> String {
    match arrow.version.as_deref() {
        Some(v) if !v.is_empty() => format!("{}@{v}", arrow.namespace),
        _ => arrow.namespace.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(version: Option<&str>) -> CollectionArrow {
        CollectionArrow {
            namespace: "github.com/rabbyte/ark".into(),
            version: version.map(Into::into),
            resolved: false,
            name: None,
            description: None,
            icon: None,
            banner: None,
            ..CollectionArrow::default()
        }
    }

    #[test]
    fn route_carries_the_version_when_there_is_one() {
        assert_eq!(
            collection_arrow_route(&member(Some("v3.1.0"))),
            "github.com/rabbyte/ark@v3.1.0"
        );
        assert_eq!(
            collection_arrow_route(&member(None)),
            "github.com/rabbyte/ark"
        );
    }
}
