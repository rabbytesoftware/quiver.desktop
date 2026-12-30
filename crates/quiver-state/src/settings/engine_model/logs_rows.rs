use crate::settings::Level;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LogsRows {
    pub is_on_disk: bool,
    pub can_reset_disk: bool,
    pub level: Level,
    pub can_reset_level: bool,
    pub level_problem: Option<String>,
}
