use super::HIDDEN;

const STARTS: [&str; 9] = [
    "<!doctype",
    "<html",
    "<head",
    "<body",
    "<div",
    "<script",
    "data:text/",
    "data:application/",
    "javascript:",
];

pub(super) fn hide(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    match STARTS.iter().filter_map(|start| lower.find(start)).min() {
        Some(at) => format!("{}{HIDDEN}", &text[..at]),
        None => text.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_ends_where_a_page_begins() {
        for (text, wanted) in [
            ("status 502: <!DOCTYPE html><p>me", "status 502: [hidden]"),
            (
                "could not load data:text/html,<p>me</p>",
                "could not load [hidden]",
            ),
            ("got <head><title>me", "got [hidden]"),
            ("got <DIV class=me>", "got [hidden]"),
            ("ran javascript:alert('me')", "ran [hidden]"),
            (
                "malformed data: expected a list",
                "malformed data: expected a list",
            ),
        ] {
            assert_eq!(hide(text), wanted);
        }
    }
}
