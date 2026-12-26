mod key;
mod param;
mod params;

pub use key::Key;
pub use param::Param;
pub use params::Params;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Message {
    Text(&'static str),
    Plural {
        one: &'static str,
        other: &'static str,
    },
}
