#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ConsoleCommand {
    pub path: Vec<String>,
    pub short: String,
    pub usage: String,
}
