use super::TileKind;
use crate::arrow_details::banner::Action;
use crate::domain::ArrowState;
use crate::downloads::CardJob;
use crate::namespace::bare_namespace;
use crate::tile::{BadgePolicy, Interface, Marks};

#[derive(Clone, PartialEq, Debug)]
pub struct TileInput {
    pub kind: TileKind,
    pub namespace: String,
    pub opens: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub icon: Option<String>,
    pub banner: Option<String>,
    pub state: Option<ArrowState>,
    pub user_installed: bool,
    pub can_start: bool,
    pub starts_on_the_host: bool,
    pub custom_badge: Option<String>,
    pub policy: BadgePolicy,
    pub marks: Marks,
    pub interface: Interface,
    pub steps_done: Option<f32>,
    pub job: Option<CardJob>,
    pub offered: Vec<Action>,
    pub runs_a_method: bool,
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
            opens: bare_namespace(namespace).into(),
            name: name.into(),
            version: String::new(),
            description: String::new(),
            icon: None,
            banner: None,
            state: None,
            user_installed: false,
            can_start: false,
            starts_on_the_host: false,
            custom_badge: None,
            policy: BadgePolicy::ActivityOnly,
            marks: Marks::default(),
            interface: Interface::None,
            steps_done: None,
            job: None,
            offered: Vec::new(),
            runs_a_method: false,
            page_of: None,
            host_platform: None,
        }
    }
}
