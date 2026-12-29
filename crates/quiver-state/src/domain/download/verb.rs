#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DownloadVerb {
    #[default]
    Install,
    Update,
    Switch,
}
