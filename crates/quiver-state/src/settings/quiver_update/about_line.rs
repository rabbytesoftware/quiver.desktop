#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AboutLine<'a> {
    Problem(&'a str),
    Ahead(&'a str),
}
