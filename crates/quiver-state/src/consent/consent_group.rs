use super::{ConsentArrow, ConsentPort};
use crate::domain::{ConsentPermission, INTERNET};
use crate::i18n::en::arrow_page::consent;
use crate::i18n::Translator;
use crate::namespace::name_in;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsentGroup {
    pub kind: String,
    pub service: Option<String>,
    pub ports: Vec<ConsentPort>,
}

impl ConsentGroup {
    pub(super) fn of(
        permission: &ConsentPermission,
        own: &str,
        arrows: &[ConsentArrow],
    ) -> Self {
        let arrow = arrows
            .iter()
            .find(|arrow| arrow.namespace == permission.arrow);
        let protocol = |name: &str| {
            let port = arrow?.ports.iter().find(|port| port.name == name)?;
            Some(port.protocol)
        };
        let name = arrow.map_or_else(
            || name_in(&permission.arrow).into(),
            |arrow| arrow.name.clone(),
        );
        Self {
            kind: permission.kind.clone(),
            service: (permission.arrow != own).then_some(name),
            ports: permission
                .ports
                .iter()
                .map(|name| ConsentPort {
                    name: name.clone(),
                    protocol: protocol(name),
                })
                .collect(),
        }
    }

    pub fn heading(
        &self,
        tr: &Translator,
    ) -> String {
        match self.kind.as_str() {
            INTERNET => tr.t(consent::INTERNET),
            other => other.to_string(),
        }
    }
}
