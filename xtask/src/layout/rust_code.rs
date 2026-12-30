use super::blanked::Blanked;
use super::piece::Piece;

const COMMENT: &str = "//";
const OPEN: &str = "/*";
const CLOSE: &str = "*/";
const RAW: char = 'r';
const ESCAPE: char = '\\';
const LONGEST_CHARACTER: usize = "'\\u{10ffff}'".len();

pub(super) fn rust_code(source: &str) -> Blanked {
    Blanked::of(source, piece_of_rust)
}

pub(super) fn code_like_c(source: &str) -> Blanked {
    Blanked::of(source, piece_like_c)
}

fn piece_of_rust(
    before: Option<char>,
    rest: &str,
) -> Piece {
    comment(rest)
        .or_else(|| raw_text(before, rest))
        .or_else(|| character(rest))
        .or_else(|| text(rest, &['"']))
        .unwrap_or_else(|| one_letter(rest))
}

fn piece_like_c(
    _before: Option<char>,
    rest: &str,
) -> Piece {
    comment(rest)
        .or_else(|| text(rest, &['"', '\'', '`']))
        .unwrap_or_else(|| one_letter(rest))
}

fn one_letter(rest: &str) -> Piece {
    Piece::Code(rest.chars().next().map_or(1, char::len_utf8))
}

fn comment(rest: &str) -> Option<Piece> {
    if rest.starts_with(COMMENT) {
        return Some(Piece::Comment(rest.find('\n').unwrap_or(rest.len())));
    }
    rest.starts_with(OPEN)
        .then(|| Piece::Comment(end_of_block(rest)))
}

fn end_of_block(rest: &str) -> usize {
    let mut at = OPEN.len();
    let mut open = 1;
    while open > 0 {
        let Some(close) = rest[at..].find(CLOSE) else {
            return rest.len();
        };
        let end = at + close + CLOSE.len();
        open += rest[at..end].matches(OPEN).count();
        open -= 1;
        at = end;
    }
    at
}

fn raw_text(
    before: Option<char>,
    rest: &str,
) -> Option<Piece> {
    let goes_on = before.is_some_and(|letter| letter.is_alphanumeric() && letter != 'b');
    if goes_on || before == Some('_') {
        return None;
    }
    let marks = rest.strip_prefix(RAW)?;
    let hashes = marks.len() - marks.trim_start_matches('#').len();
    let written = marks[hashes..].strip_prefix('"')?;
    let close = format!("\"{}", "#".repeat(hashes));
    let begins = rest.len() - written.len();
    let ends = written.find(&close).map(|at| begins + at + close.len());
    Some(Piece::Text(ends.unwrap_or(rest.len())))
}

fn character(rest: &str) -> Option<Piece> {
    let inside = rest.strip_prefix('\'')?;
    let letter = inside.chars().next()?;
    let from = match letter {
        ESCAPE => ESCAPE.len_utf8() + inside.chars().nth(1)?.len_utf8(),
        _ => letter.len_utf8(),
    };
    let close = inside[from..].find('\'')?;
    let length = "'".len() + from + close + "'".len();
    let is_one = close == 0 || (letter == ESCAPE && length <= LONGEST_CHARACTER);
    is_one.then_some(Piece::Text(length))
}

fn text(
    rest: &str,
    quotes: &[char],
) -> Option<Piece> {
    let quote = rest.chars().next().filter(|first| quotes.contains(first))?;
    let mut is_escaped = false;
    for (at, letter) in rest.char_indices().skip(1) {
        if letter == quote && !is_escaped {
            return Some(Piece::Text(at + quote.len_utf8()));
        }
        is_escaped = letter == ESCAPE && !is_escaped;
    }
    Some(Piece::Text(rest.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comment_is_found_where_it_stands_and_not_inside_a_text() {
        for (source, comments) in [
            ("let a = 1;\n// why\n", vec![2]),
            ("let a = 1; // why", vec![1]),
            ("/// what\nfn a() {}\n//! more", vec![1, 3]),
            ("/* a /* b */ c */ fn a() {}\n/* d */", vec![1, 2]),
            (r#"let a = "https://a.b"; let b = "\"//";"#, vec![]),
            (r##"let a = r#"" // "#; let b = br"\";"##, vec![]),
            (r#"let a = ('"', '\'', '\\', '\u{1F600}', "//");"#, vec![]),
            ("fn a<'a>(b: &'a str) -> &'a str { b } // c", vec![1]),
        ] {
            assert_eq!(rust_code(source).comments, comments, "{source}");
        }
    }

    #[test]
    fn what_is_left_has_every_line_and_no_text() {
        let source = "a(\"one\ntwo\", 'é');\n// why\nb();";
        assert_eq!(rust_code(source).code, "a(    \n    ,    );\n      \nb();");
    }

    #[test]
    fn a_script_has_three_kinds_of_quotes() {
        let source = "a('//', `//`, \"//\"); /* why */";
        assert_eq!(code_like_c(source).comments, [1]);
    }
}
