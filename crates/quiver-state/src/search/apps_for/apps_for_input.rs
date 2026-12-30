use crate::domain::{ArrowEntry, SearchEntry};

#[derive(Clone, Copy, Debug)]
pub struct AppsForInput<'a> {
    pub answer: &'a [SearchEntry],
    pub library: &'a [ArrowEntry],
    pub left_out: &'a [&'a str],
    pub words: &'a str,
    pub filter: &'a str,
}
