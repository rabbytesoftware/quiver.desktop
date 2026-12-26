use super::{ConsentArrow, ConsentGroup};
use crate::arrow_details::banner::Action;
use crate::domain::{ArrowDetail, ConsentPermission};
use crate::i18n::en::arrow_page::consent;
use crate::i18n::{Params, Translator};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsentQuestion {
    pub arrow: String,
    pub action: Action,
    pub groups: Vec<ConsentGroup>,
    pub permissions: Vec<ConsentPermission>,
}

impl ConsentQuestion {
    pub fn new(
        detail: &ArrowDetail,
        action: &Action,
        asked: &[ConsentPermission],
        permissions: Vec<ConsentPermission>,
        arrows: &[ConsentArrow],
    ) -> Self {
        Self {
            arrow: detail.name.clone(),
            action: action.clone(),
            groups: asked
                .iter()
                .map(|permission| ConsentGroup::of(permission, &detail.namespace, arrows))
                .collect(),
            permissions,
        }
    }

    pub fn title(
        &self,
        tr: &Translator,
    ) -> String {
        let params = Params::new()
            .with("method", self.action.label(tr).as_str())
            .with("arrow", self.arrow.as_str());
        tr.t_with(consent::TITLE, &params)
    }
}
