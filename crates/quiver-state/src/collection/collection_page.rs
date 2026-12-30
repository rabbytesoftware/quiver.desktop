use super::{member_cards, MemberCard};
use crate::domain::{ArrowEntry, CollectionDetail};
use crate::queries::QueryState;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum CollectionPage {
    #[default]
    Loading,
    Failed,
    Shown {
        detail: Box<CollectionDetail>,
        members: Vec<MemberCard>,
    },
}

impl CollectionPage {
    pub fn of(
        read: QueryState<CollectionDetail>,
        library: &[ArrowEntry],
    ) -> Self {
        match (read.data, read.error) {
            (Some(detail), _) => Self::Shown {
                members: member_cards(&detail.arrows, library),
                detail: Box::new(detail),
            },
            (None, Some(_)) => Self::Failed,
            (None, None) => Self::Loading,
        }
    }

    pub fn banner(&self) -> Option<&str> {
        match self {
            Self::Shown { detail, .. } => detail.media.banner.as_deref(),
            Self::Loading | Self::Failed => None,
        }
    }

    pub fn icon(&self) -> Option<&str> {
        match self {
            Self::Shown { detail, .. } => detail.media.icon.as_deref(),
            Self::Loading | Self::Failed => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_read_without_an_answer_is_told_from_one_that_failed() {
        for (error, expected) in [
            (None, CollectionPage::Loading),
            (Some("refused".to_owned()), CollectionPage::Failed),
        ] {
            let read = QueryState {
                error,
                ..QueryState::default()
            };
            let page = CollectionPage::of(read, &[]);
            assert_eq!((page.banner(), &page), (None, &expected));
        }
    }
}
