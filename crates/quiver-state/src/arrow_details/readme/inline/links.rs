use super::reading::read;
use super::skipping::{closing_bracket, CODE, ESCAPE};
use super::{InlineRead, InlineStyle};

const SCHEMES: [&str; 2] = ["https://", "http://"];
const AFTER_AN_ADDRESS: [char; 6] = ['.', ',', ':', ';', '!', '?'];
const LABEL: [char; 2] = ['[', ']'];
const TARGET: [char; 2] = ['(', ')'];
const NOT_IN_A_TARGET: [char; 6] = [' ', '<', '"', '\'', '&', ESCAPE];

pub(super) fn link(
    rest: &str,
    style: &InlineStyle,
) -> Option<InlineRead> {
    let label = &rest[LABEL[0].len_utf8()..];
    let Some(label_end) = closing_bracket(label, LABEL) else {
        return Some(InlineRead::plain(&rest[..LABEL[0].len_utf8()], style));
    };
    let after = &label[label_end + LABEL[1].len_utf8()..];
    let target = after.strip_prefix(TARGET[0])?;
    let target_end = closing_bracket(target, TARGET)?;
    let url = target[..target_end].trim();
    if url.is_empty() || url.contains(NOT_IN_A_TARGET) || style.link.is_some() {
        return None;
    }
    let of_link = InlineStyle {
        link: Some(url.to_owned()),
        ..style.clone()
    };
    let left = target[target_end..].len() - TARGET[1].len_utf8();
    Some(InlineRead {
        pieces: read(&label[..label_end], &of_link)?,
        length: rest.len() - left,
    })
}

pub(super) fn starts_an_address(rest: &str) -> bool {
    SCHEMES.iter().any(|scheme| {
        let start = rest.get(..scheme.len());
        start.is_some_and(|start| start.eq_ignore_ascii_case(scheme))
    })
}

pub(super) fn address(
    rest: &str,
    before: Option<char>,
    style: &InlineStyle,
) -> Option<InlineRead> {
    let is_plainly_one = SCHEMES.iter().any(|scheme| rest.starts_with(scheme));
    let stands_free = before.is_none_or(|before| before.is_whitespace() || before == TARGET[0]);
    if !is_plainly_one || !stands_free || *style != InlineStyle::default() {
        return None;
    }
    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let address = rest[..end].trim_end_matches(AFTER_AN_ADDRESS);
    let is_whole = address.ends_with(|last: char| last.is_ascii_alphanumeric() || last == '/');
    if !is_whole || address.contains(['<', '&', ESCAPE, CODE, '*', '~', '[', ']']) {
        return None;
    }
    let of_link = InlineStyle {
        link: Some(address.to_owned()),
        ..style.clone()
    };
    Some(InlineRead::plain(address, &of_link))
}
