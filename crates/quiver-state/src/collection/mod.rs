mod member_card;

use crate::domain::CollectionDetail;
use crate::i18n::{en::design, Key};

pub use member_card::{member_cards, MemberCard};

pub fn unresolved_count(detail: &CollectionDetail) -> usize {
    detail.arrows.iter().filter(|arrow| !arrow.resolved).count()
}

pub fn follow_label(is_followed: bool) -> Key {
    match is_followed {
        true => design::COLLECTION_FOLLOWING,
        false => design::COLLECTION_FOLLOW,
    }
}
