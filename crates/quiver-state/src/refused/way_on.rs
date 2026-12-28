use crate::arrow_details::invoke::StartRequest;
use crate::i18n::en::arrow_page::page;
use crate::i18n::{Params, Translator};

#[derive(Debug, Clone, PartialEq)]
pub enum WayOn {
    Anyway(StartRequest),
    Configure { host: String, arrow: String },
}

impl WayOn {
    pub fn host(&self) -> &str {
        match self {
            Self::Anyway(request) => &request.host,
            Self::Configure { host, .. } => host,
        }
    }

    pub fn label(
        &self,
        tr: &Translator,
    ) -> String {
        match self {
            Self::Anyway(request) => {
                let action = request.action.label(tr);
                tr.t_with(page::ANYWAY, &Params::new().with("action", action))
            }
            Self::Configure { .. } => tr.t(page::CONFIGURE),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::Action;

    #[test]
    fn a_way_on_has_the_words_of_its_button_and_the_host_it_is_for() {
        let request = StartRequest::new("lab", "game", Action::AddToLibrary);
        let configure = WayOn::Configure {
            host: "local".into(),
            arrow: "game".into(),
        };
        let tr = Translator::default();
        for (way_on, words, host) in [
            (WayOn::Anyway(request), "Add to Library anyway", "lab"),
            (configure, "Configure", "local"),
        ] {
            assert_eq!((way_on.label(&tr).as_str(), way_on.host()), (words, host));
        }
    }
}
