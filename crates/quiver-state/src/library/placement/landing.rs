#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Landing {
    Before(String),
    After(String),
    Into(String),
    End,
}
