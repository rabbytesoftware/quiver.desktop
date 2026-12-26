use crate::domain::ArrowEntry;
use crate::library::rows::row_named;
use crate::namespace::name_in;

pub fn named_among(rows: &[ArrowEntry]) -> impl Fn(&str) -> String + '_ {
    |namespace| {
        let row = row_named(rows, namespace);
        row.map_or_else(|| name_in(namespace).to_owned(), |row| row.name.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_gives_its_name_and_a_namespace_without_one_its_last_part() {
        let rows = [ArrowEntry {
            namespace: "github.com/a/b@v1".into(),
            name: "Game".into(),
            ..ArrowEntry::default()
        }];
        let name_of = named_among(&rows);
        assert_eq!(name_of("github.com/a/b@v1"), "Game");
        assert_eq!(name_of("github.com/a/b"), "Game");
        assert_eq!(name_of("github.com/a/tool@v1"), "tool");
    }
}
