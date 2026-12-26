use crate::arrow_details::banner::Action;
use crate::i18n::{Key, Params, Translator};

const NAME: &str = "name";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuLabel {
    Text(Key),
    About(Key, String),
    Own(String),
    Of(Action),
}

impl MenuLabel {
    pub fn read(
        &self,
        translator: &Translator,
    ) -> String {
        match self {
            Self::Text(key) => translator.t(*key),
            Self::About(key, name) => {
                translator.t_with(*key, &Params::new().with(NAME, name.clone()))
            }
            Self::Own(text) => text.clone(),
            Self::Of(action) => action.label(translator),
        }
    }
}
