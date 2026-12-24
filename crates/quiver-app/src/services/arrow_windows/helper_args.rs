use super::embedded::PageHome;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelperArgs {
    pub url: String,
    pub title: String,
    pub home: PageHome,
}
