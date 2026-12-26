#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Literal {
    pub text: String,
    pub begins: usize,
}

pub fn string_literals(source: &str) -> Vec<Literal> {
    let bytes = source.as_bytes();
    let mut literals = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        at = match bytes[at] {
            b'/' if source[at..].starts_with("//") => end_of_line(source, at),
            b'\'' if source[at..].starts_with("'\"'") => at + "'\"'".len(),
            b'"' => {
                let hashes = hashes_before(bytes, at);
                let end = end_of_literal(source, at + 1, hashes);
                literals.push(Literal {
                    text: source[at + 1..end].to_owned(),
                    begins: at,
                });
                end + 1 + hashes.unwrap_or_default()
            }
            _ => at + 1,
        };
    }
    literals
}

fn end_of_line(
    source: &str,
    at: usize,
) -> usize {
    source[at..].find('\n').map_or(source.len(), |end| at + end)
}

fn hashes_before(
    bytes: &[u8],
    at: usize,
) -> Option<usize> {
    let hashes = bytes[..at]
        .iter()
        .rev()
        .take_while(|byte| **byte == b'#')
        .count();
    let mark = at.checked_sub(hashes + 1)?;
    (bytes[mark] == b'r').then_some(hashes)
}

fn end_of_literal(
    source: &str,
    from: usize,
    hashes: Option<usize>,
) -> usize {
    if let Some(hashes) = hashes {
        let end = format!("\"{}", "#".repeat(hashes));
        return source[from..]
            .find(&end)
            .map_or(source.len() - 1, |at| from + at);
    }
    let mut is_escaped = false;
    for (at, byte) in source.bytes().enumerate().skip(from) {
        match byte {
            _ if is_escaped => is_escaped = false,
            b'\\' => is_escaped = true,
            b'"' => return at,
            _ => {}
        }
    }
    source.len() - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_is_read_and_nothing_else() {
        let source = r###"a("one"); // "no"
            b('"', "t\"wo", r"thr\", r#"fo"ur"#); c("é", "")"###;
        let texts: Vec<_> = string_literals(source)
            .into_iter()
            .map(|literal| literal.text)
            .collect();
        assert_eq!(texts, ["one", r#"t\"wo"#, r"thr\", r#"fo"ur"#, "é", ""]);
    }
}
