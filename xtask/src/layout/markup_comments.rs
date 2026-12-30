const OPENS: &str = "<!--";

pub(super) fn markup_comments(source: &str) -> Vec<usize> {
    let numbered = source.lines().zip(1..);
    numbered
        .filter(|(line, _)| line.contains(OPENS))
        .map(|(_, number)| number)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comment_is_named_by_the_line_it_begins_on() {
        let source = "# A title\n<!-- why\nand more -->\n<svg/> <!-- how -->\n";
        assert_eq!(markup_comments(source), [2, 4]);
    }

    #[test]
    fn a_title_or_an_exclamation_is_no_comment() {
        assert!(markup_comments("# A title\n<!DOCTYPE plist>\n").is_empty());
    }
}
