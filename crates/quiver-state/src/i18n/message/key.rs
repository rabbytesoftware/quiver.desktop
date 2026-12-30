#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Key(&'static str);

impl Key {
    pub(crate) const fn new(id: &'static str) -> Self {
        Self(id)
    }

    pub const fn id(self) -> &'static str {
        self.0
    }
}
