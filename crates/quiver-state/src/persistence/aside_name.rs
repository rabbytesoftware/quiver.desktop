pub fn aside_name(
    key: &str,
    is_taken: impl Fn(&str) -> bool,
) -> String {
    let mut number = 1;
    let mut name = format!("{key}.unreadable-{number}");
    while is_taken(&name) {
        number += 1;
        name = format!("{key}.unreadable-{number}");
    }
    name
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
}
