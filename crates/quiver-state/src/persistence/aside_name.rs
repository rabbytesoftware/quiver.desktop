const MARK: &str = ".unreadable-";

pub fn aside_name(
    key: &str,
    is_taken: impl Fn(&str) -> bool,
) -> String {
    let mut number = 1;
    let mut name = format!("{key}{MARK}{number}");
    while is_taken(&name) {
        number += 1;
        name = format!("{key}{MARK}{number}");
    }
    name
}

pub fn original_name(name: &str) -> Option<&str> {
    let (original, number) = name.rsplit_once(MARK)?;
    number.parse::<u32>().is_ok().then_some(original)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_is_taken_is_never_given_again() {
        for (taken, expected) in [
            (vec![], "local.unreadable-1"),
            (vec!["local.unreadable-1"], "local.unreadable-2"),
        ] {
            let name = aside_name("local", |name| taken.contains(&name));
            assert_eq!(name, expected);
        }
    }

    #[test]
    fn only_a_name_given_to_what_was_set_aside_has_an_original() {
        for (name, original) in [
            ("local.unreadable-1", Some("local")),
            ("s.json.unreadable-12", Some("s.json")),
            ("local", None),
            ("local.unreadable-", None),
            ("local.unreadable-one", None),
        ] {
            assert_eq!(original_name(name), original, "{name}");
        }
    }
}
