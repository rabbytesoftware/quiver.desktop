#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdPattern {
    pieces: Vec<String>,
}

impl IdPattern {
    pub fn is_written_like_one(text: &str) -> bool {
        let is_part = |letter: char| letter.is_ascii_alphanumeric() || "_.@:/-{}?".contains(letter);
        text.starts_with(|first: char| first.is_ascii_lowercase() || first == '{')
            && text.chars().all(is_part)
    }

    pub fn of(text: &str) -> Self {
        let mut pieces = Vec::new();
        let mut rest = text;
        while let Some((before, after)) = rest.split_once('{') {
            pieces.push(before.to_owned());
            rest = after.split_once('}').map_or("", |(_, after)| after);
        }
        pieces.push(rest.to_owned());
        Self { pieces }
    }

    pub fn start(&self) -> &str {
        self.pieces.first().map_or("", String::as_str)
    }

    pub fn is_exact(&self) -> bool {
        self.pieces.len() == 1
    }

    pub fn names_something(&self) -> bool {
        let mut pieces = self.pieces.iter();
        pieces.any(|piece| piece.contains(|letter: char| letter.is_ascii_alphabetic()))
    }

    pub fn matches(
        &self,
        id: &str,
    ) -> bool {
        match self.pieces.split_first() {
            Some((start, rest)) => id
                .strip_prefix(start.as_str())
                .is_some_and(|id| filled(rest, id)),
            None => false,
        }
    }

    pub fn owners_in<'a>(
        &self,
        id: &'a str,
    ) -> Vec<&'a str> {
        let Some((start, rest)) = self.pieces.split_first() else {
            return Vec::new();
        };
        if !start.is_empty() {
            return Vec::new();
        }
        let ends = id.char_indices().skip(1).map(|(end, _)| end);
        ends.map(|end| id.split_at(end))
            .filter(|(_, after)| begins(rest, after))
            .map(|(owner, _)| owner)
            .collect()
    }
}

fn begins(
    pieces: &[String],
    text: &str,
) -> bool {
    let Some((first, rest)) = pieces.split_first() else {
        return text.is_empty();
    };
    text.strip_prefix(first.as_str())
        .is_some_and(|text| filled(rest, text))
}

fn filled(
    pieces: &[String],
    text: &str,
) -> bool {
    if pieces.is_empty() {
        return text.is_empty();
    }
    let ends = text.char_indices().skip(1).map(|(end, _)| end);
    let mut rests = ends.chain([text.len()]).filter_map(|end| text.get(end..));
    !text.is_empty() && rests.any(|rest| begins(pieces, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_filled_in_stands_for_any_text_but_none() {
        for (pattern, id, wanted) in [
            ("arrow.notice", "arrow.notice", true),
            ("arrow.notice", "arrow.notice.close", false),
            ("arrow.action.{}", "arrow.action.start", true),
            ("arrow.action.{}", "arrow.action.", false),
            ("remote.row.{id}.menu", "remote.row.lab.menu", true),
            ("remote.row.{id}.menu", "remote.row.lab.switch", false),
            ("a.{x}.{y}", "a.b.c.d", true),
        ] {
            assert_eq!(IdPattern::of(pattern).matches(id), wanted, "{pattern} {id}");
        }
    }

    #[test]
    fn an_id_that_begins_with_its_owner_names_every_owner_it_may_have() {
        let tile = IdPattern::of("{screen}.tile.{ns}");
        assert_eq!(tile.owners_in("home.library.tile.a"), ["home.library"]);
        assert_eq!(tile.owners_in("home.library"), Vec::<&str>::new());
        let close = IdPattern::of("{}.close");
        assert_eq!(close.owners_in("arrow.notice.close"), ["arrow.notice"]);
        assert!(IdPattern::of("arrow.{}").owners_in("arrow.a").is_empty());
    }

    #[test]
    fn only_a_text_with_letters_names_something() {
        for (text, wanted) in [("{}.{}", false), ("{}-{}", false), ("{}.close", true)] {
            assert_eq!(IdPattern::of(text).names_something(), wanted, "{text}");
        }
    }
}
