use super::{RevealFacts, TileKind};
use crate::arrow_details::RunState;
use crate::i18n::Key;
use crate::tile::{BadgePolicy, Interface, Marks};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TileInput {
    pub kind: TileKind,
    pub namespace: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub icon: Option<String>,
    pub banner: Option<String>,
    pub state: Option<RunState>,
    pub user_installed: bool,
    pub update_ahead: bool,
    pub start_label: Option<Key>,
    pub custom_badge: Option<String>,
    pub policy: BadgePolicy,
    pub reveal: RevealFacts,
    pub marks: Marks,
    pub interface: Interface,
    pub page_of: Option<String>,
    pub host_platform: Option<String>,
}

impl TileInput {
    pub fn arrow(
        namespace: &str,
        name: &str,
    ) -> Self {
        Self {
            kind: TileKind::Arrow,
            namespace: namespace.into(),
            name: name.into(),
            version: String::new(),
            description: String::new(),
            icon: None,
            banner: None,
            state: None,
            user_installed: false,
            update_ahead: false,
            start_label: None,
            custom_badge: None,
            policy: BadgePolicy::ActivityOnly,
            reveal: RevealFacts::default(),
            marks: Marks::default(),
            interface: Interface::None,
            page_of: None,
            host_platform: None,
        }
    }
}
