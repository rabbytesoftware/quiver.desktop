use std::ops::Range;

use super::named_secrets::is_of_a_word;
use super::secret_name::SecretName;
use super::{own_name, quoted, HIDDEN};

const SIGNS: [char; 2] = [':', '='];
const LISTS: [char; 2] = ['[', '{'];
const DIGITS_OF_A_CODE: usize = 6;
const PROSE: [&str; 28] = [
    "and", "are", "at", "by", "can", "cannot", "could", "expired", "failed", "for", "from", "has",
    "in", "is", "must", "not", "of", "on", "or", "refused", "store", "stored", "that", "to",
    "token", "waits", "was", "with",
];

pub(super) fn after(
    name: SecretName,
    text: &str,
) -> Option<Range<usize>> {
    match name {
        SecretName::Code => code(text),
        _ => set_with_a_sign(name, text)
            .or_else(|| next_in_a_list(text))
            .or_else(|| next_word(name, text)),
    }
}

fn code(text: &str) -> Option<Range<usize>> {
    let value = text.trim_start_matches(|letter: char| {
        letter.is_whitespace() || quoted::is_a_quote(letter) || SIGNS.contains(&letter)
    });
    let value = quoted::past_the_quotes(past_the_wrapping(value));
    let after = value.trim_start_matches(|letter: char| letter.is_ascii_digit());
    let is_a_code =
        value.len() - after.len() == DIGITS_OF_A_CODE && !after.starts_with(is_of_a_word);
    let start = text.len() - value.len();
    is_a_code.then_some(start..start + DIGITS_OF_A_CODE)
}

fn set_with_a_sign(
    name: SecretName,
    text: &str,
) -> Option<Range<usize>> {
    let after_sign = quoted::past_the_quotes(text)
        .trim_start()
        .strip_prefix(SIGNS)?;
    let value = after_sign.trim_start();
    let between = &after_sign[..after_sign.len() - value.len()];
    if between.contains('\n') && own_name::begins(value) {
        return None;
    }
    Some(within(text, value, whole_value(name, value)))
}

fn next_in_a_list(text: &str) -> Option<Range<usize>> {
    let after_quote = quoted::past_the_quotes(text);
    if after_quote.len() == text.len() {
        return None;
    }
    let value = after_quote.trim_start().strip_prefix(',')?.trim_start();
    Some(within(text, value, quoted::inside(value)?))
}

fn next_word(
    name: SecretName,
    text: &str,
) -> Option<Range<usize>> {
    let value = text.trim_start_matches([' ', '\t']);
    if value.len() == text.len() {
        return None;
    }
    if let Some(inside) = quoted::inside(value) {
        return Some(within(text, value, inside));
    }
    let end = value
        .find(|letter: char| letter.is_whitespace() || letter == '"')
        .unwrap_or(value.len());
    let is_hidden = match name {
        SecretName::Flag => true,
        SecretName::Secret => value.starts_with(is_of_a_word) && !is_prose(&value[..end]),
        _ => false,
    };
    is_hidden.then(|| within(text, value, 0..end))
}

fn is_prose(word: &str) -> bool {
    PROSE.contains(&word.trim_end_matches([':', ',', '.', ';', ')']))
}

fn whole_value(
    name: SecretName,
    value: &str,
) -> Range<usize> {
    let inner = past_the_wrapping(value);
    let start = value.len() - inner.len();
    let to_the_end_of_the_line = start..start + inner.find('\n').unwrap_or(inner.len());
    if opens_a_list(inner) {
        return start..value.len();
    }
    if let Some(inside) = quoted::inside(inner) {
        let is_alone = quoted::past_the_quotes(&inner[inside.end..]).starts_with(')');
        return match start == 0 || is_alone {
            true => start + inside.start..start + inside.end,
            false => to_the_end_of_the_line,
        };
    }
    match start > 0 || name == SecretName::Header {
        true => to_the_end_of_the_line,
        false => 0..own_name::end_of_the_value(value),
    }
}

fn opens_a_list(value: &str) -> bool {
    let after_word = value.trim_start_matches(is_of_a_word);
    let is_a_type = after_word.len() < value.len() && after_word.trim_start().starts_with('{');
    is_a_type || (value.starts_with(LISTS) && !value.starts_with(HIDDEN))
}

fn past_the_wrapping(value: &str) -> &str {
    let mut inner = value;
    while let Some(wrapped) = inner.trim_start_matches(is_of_a_word).strip_prefix('(') {
        inner = wrapped;
    }
    inner
}

fn within(
    text: &str,
    value: &str,
    part: Range<usize>,
) -> Range<usize> {
    let start = text.len() - value.len();
    start + part.start..start + part.end
}
