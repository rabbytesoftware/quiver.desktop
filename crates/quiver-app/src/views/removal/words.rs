use quiver_state::arrow_details::removal::Removal;
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::Key;

pub(super) struct Words {
    pub title: Key,
    pub deletes: Option<Key>,
    pub extensions: Key,
    pub confirm: Key,
}

impl Words {
    pub fn of(removal: Removal) -> Self {
        match removal {
            Removal::RemoveFromLibrary => Self {
                title: keys::LEAVING_TITLE,
                deletes: Some(keys::LEAVING_DELETES),
                extensions: keys::LEAVING_EXTENSIONS,
                confirm: keys::REMOVE,
            },
            Removal::Uninstall => Self {
                title: keys::REMOVAL_TITLE,
                deletes: None,
                extensions: keys::REMOVAL_EXTENSIONS,
                confirm: keys::UNINSTALL,
            },
        }
    }
}
