use crate::arrow_details::banner::Action;
use crate::i18n::en::arrow_page::page;
use crate::i18n::{Params, Translator};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeAction {
    Anyway { action: Action, arrow: String },
    Configure,
}

impl NoticeAction {
    pub fn id(&self) -> String {
        match self {
            Self::Anyway { action, .. } => format!("{}-anyway", action.id()),
            Self::Configure => "configure".to_owned(),
        }
    }

    pub fn label(
        &self,
        tr: &Translator,
    ) -> String {
        match self {
            Self::Anyway { action, .. } => {
                let action = action.label(tr);
                tr.t_with(page::ANYWAY, &Params::new().with("action", action))
            }
            Self::Configure => tr.t(page::CONFIGURE),
        }
    }
}
