#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PathStatus {
    pub bin_dir: String,
    pub on_path: bool,
    pub configured: bool,
    pub files: Vec<String>,
}
