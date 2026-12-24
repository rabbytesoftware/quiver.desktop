#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkTarget {
    Page,
    Frame,
    SystemBrowser,
    Refuse,
}
