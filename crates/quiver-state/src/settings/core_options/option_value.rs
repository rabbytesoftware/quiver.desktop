#[derive(Clone, PartialEq, Debug)]
pub enum OptionValue {
    Toggle(bool),
    Text(String),
}
