use crate::services::arrow_windows::embedded::parent::ParentHandle;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageHome {
    MainWindow,
    Own(ParentHandle),
}
