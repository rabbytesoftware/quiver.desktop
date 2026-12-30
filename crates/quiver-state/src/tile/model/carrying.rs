use super::{TileInput, TileKind};

impl TileInput {
    pub fn can_be_carried(&self) -> bool {
        self.kind == TileKind::Arrow && self.marks.extends.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Extends;
    use crate::tile::Marks;

    #[test]
    fn an_extension_and_a_collection_stay_where_they_are() {
        let arrow = TileInput::arrow("github.com/a/b", "B");
        let extension = TileInput {
            marks: Marks {
                extends: Some(Extends::default()),
                ..Marks::default()
            },
            ..arrow.clone()
        };
        let collection = TileInput {
            kind: TileKind::Collection,
            ..arrow.clone()
        };
        for (card, expected) in [(arrow, true), (extension, false), (collection, false)] {
            assert_eq!(card.can_be_carried(), expected, "{card:?}");
        }
    }
}
