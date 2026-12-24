use crate::arrow_details::RunState;
use crate::domain::ArrowEntry;
use crate::dto::arrow::ArrowListResponseItemDto;
use crate::tile::{AcceptedType, Extends};

#[derive(Clone, Debug, PartialEq)]
pub struct LibraryArrow {
    pub entry: ArrowEntry,
    pub extends: Option<Extends>,
    pub accepts: Vec<AcceptedType>,
    pub parent: Option<String>,
}

impl From<ArrowEntry> for LibraryArrow {
    fn from(entry: ArrowEntry) -> Self {
        Self {
            entry,
            extends: None,
            accepts: Vec::new(),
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
            extends: Extends::read(item.extends.as_ref()),
            accepts: AcceptedType::read_all(item.accepts.as_deref()),
            parent: item.parent.clone().filter(|parent| !parent.is_empty()),
            ..self
        }
    }

    pub fn is_extension(&self) -> bool {
        self.extends.is_some()
    }

    pub fn is_on_disk(&self) -> bool {
        !matches!(
            RunState::from(self.entry.state),
            RunState::Absent | RunState::Removed
        )
    }

    pub fn type_key(&self) -> Option<&str> {
        self.extends
            .as_ref()
            .map(|extends| extends.extension_type.as_str())
    }

    pub fn type_label_in(
        &self,
        app: &Self,
    ) -> Option<String> {
        let key = self.type_key()?;
        let accepted = app.accepts.iter().find(|accepted| accepted.key == key);
        Some(accepted.map_or(key, |accepted| &accepted.label).to_owned())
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
            extends: Some(Extends {
                namespace: extends.into(),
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
    use crate::domain::ArrowState;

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
                LibraryArrow {
                    accepts: vec![
                        AcceptedType {
                            key: "extension".into(),
                            label: "Extension".into(),
                            plural: "Extensions".into(),
                        },
                        AcceptedType {
                            key: "theme".into(),
                            label: "Theme".into(),
                            plural: "Themes".into(),
                        }
                    ],
                    ..plain("github.com/char2cs/crowbar")
                },
                LibraryArrow {
                    extends: Some(Extends {
                        namespace: "github.com/char2cs/crowbar".into(),
                        extension_type: "extension".into(),
                    }),
                    parent: Some("github.com/char2cs/crowbar@stable".into()),
                    ..plain("github.com/acme/crowbar-jira")
                },
                plain("github.com/acme/blender"),
            ]
        );
    }

    #[test]
    fn an_arrow_is_on_disk_until_it_is_removed() {
        for (state, expected) in [
            (ArrowState::Absent, false),
            (ArrowState::Removed, false),
            (ArrowState::Ready, true),
            (ArrowState::Uninstalling, true),
        ] {
            let mut arrow = plain("a");
            arrow.entry.state = state;
            assert_eq!(arrow.is_on_disk(), expected, "{state:?}");
        }
    }
}
