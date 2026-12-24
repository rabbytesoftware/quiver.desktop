#[derive(Clone)]
pub enum MenuEntry {
    Item(String),
    Checked(String),
    Separator,
}
