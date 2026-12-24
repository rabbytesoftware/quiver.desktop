use super::{SavedSettings, SettingsError};
use crate::domain::ConsentPermission;

impl SavedSettings {
    pub fn allowed(
        &self,
        host: &str,
        arrow: &str,
        method: &str,
    ) -> Vec<ConsentPermission> {
        self.of(host, arrow)
            .allowed
            .remove(method)
            .unwrap_or_default()
    }

    pub fn has_allowed(
        &self,
        host: &str,
        arrow: &str,
    ) -> bool {
        !self.of(host, arrow).allowed.is_empty()
    }

    pub fn allow(
        &self,
        host: &str,
        arrow: &str,
        method: &str,
        permissions: &[ConsentPermission],
    ) -> Result<(), SettingsError> {
        self.change_arrow(host, arrow, |saved| {
            saved.allowed.insert(method.into(), permissions.to_vec());
        })
    }

    pub fn take_back(
        &self,
        host: &str,
        arrow: &str,
    ) -> Result<(), SettingsError> {
        self.change_arrow(host, arrow, |saved| saved.allowed.clear())
    }
}
