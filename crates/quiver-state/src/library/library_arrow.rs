use crate::domain::ArrowEntry;
use crate::dto::arrow::ArrowListResponseItemDto;
use crate::tile::ExtensionOf;

#[derive(Clone, Debug, PartialEq)]
pub struct LibraryArrow {
    pub entry: ArrowEntry,
    pub extension: Option<ExtensionOf>,
    pub parent: Option<String>,
}

impl From<ArrowEntry> for LibraryArrow {
    fn from(entry: ArrowEntry) -> Self {
        Self {
            entry,
            extension: None,
            parent: None,
        }
    }
}

impl LibraryArrow {
    pub fn with_extension(
        self,
        item: &ArrowListResponseItemDto,
    ) -> Self {
        Self {
            extension: ExtensionOf::read(item.extends.as_ref()),
            parent: item.parent.clone().filter(|parent| !parent.is_empty()),
            ..self
        }
    }

    pub fn is_extension(&self) -> bool {
        self.extension.is_some()
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    use super::*;
    use crate::domain::ArrowState;

    pub(crate) fn entry(
        namespace: &str,
        name: &str,
    ) -> ArrowEntry {
        ArrowEntry {
            namespace: namespace.into(),
            name: name.into(),
            description: String::new(),
            tags: vec![],
            icon: None,
            banner: None,
            version: "v1".into(),
            state: ArrowState::Ready,
            active_run: None,
            last_return: None,
            last_used_at: None,
            origin: None,
            confidence: None,
        }
    }

    pub(crate) fn plain(namespace: &str) -> LibraryArrow {
        entry(namespace, namespace).into()
    }

    pub(crate) fn used(
        namespace: &str,
        last_used_at: &str,
    ) -> LibraryArrow {
        ArrowEntry {
            last_used_at: Some(last_used_at.into()),
            ..entry(namespace, namespace)
        }
        .into()
    }

    pub(crate) fn extension(
        namespace: &str,
        extends: &str,
        parent: Option<&str>,
    ) -> LibraryArrow {
        LibraryArrow {
            extension: Some(ExtensionOf {
                parent: extends.into(),
                extension_type: "theme".into(),
            }),
            parent: parent.map(Into::into),
            ..plain(namespace)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::plain;
    use super::*;

    const LIST: &str = include_str!("../../tests/fixtures/contract/arrow_list.json");

    #[test]
    fn an_extension_carries_its_app_and_the_row_it_is_installed_in() {
        let items: Vec<ArrowListResponseItemDto> = serde_json::from_str(LIST).unwrap();
        let read: Vec<LibraryArrow> = items
            .iter()
            .map(|item| plain(&item.namespace).with_extension(item))
            .collect();
        assert_eq!(
            read,
            [
                plain("github.com/char2cs/crowbar"),
                LibraryArrow {
                    extension: Some(ExtensionOf {
                        parent: "github.com/char2cs/crowbar".into(),
                        extension_type: "extension".into(),
                    }),
                    parent: Some("github.com/char2cs/crowbar@stable".into()),
                    ..plain("github.com/acme/crowbar-jira")
                },
                plain("github.com/acme/blender"),
            ]
        );
    }
}
