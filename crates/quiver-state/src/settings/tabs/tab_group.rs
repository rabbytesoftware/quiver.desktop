use super::{SettingsGroup, SettingsTab};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TabGroup {
    pub group: SettingsGroup,
    pub host: Option<String>,
    pub tabs: Vec<SettingsTab>,
}
