#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DrawnArt {
    pub initial: String,
    pub icon: Option<String>,
    pub name: String,
    pub publisher: Option<String>,
    pub hue: u16,
}
