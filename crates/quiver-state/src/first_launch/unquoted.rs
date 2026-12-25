const QUOTES: [char; 2] = ['"', '\''];

pub(super) fn unquoted(text: &str) -> &str {
    let inside = |quote| text.strip_prefix(quote)?.strip_suffix(quote);
    QUOTES.into_iter().find_map(inside).unwrap_or(text)
}
