#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OptionKind {
    Toggle,
    Count { min: i64 },
    Duration { off: bool },
}
