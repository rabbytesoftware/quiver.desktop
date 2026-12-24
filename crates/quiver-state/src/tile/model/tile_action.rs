use crate::arrow_details::actions::ArrowActionKind;
use crate::i18n::Key;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TileAction {
    pub kind: ArrowActionKind,
    pub label: Key,
}
