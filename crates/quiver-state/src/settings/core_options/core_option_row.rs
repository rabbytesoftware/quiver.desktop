use super::{CoreOption, OptionValue};

#[derive(Clone, Debug)]
pub struct CoreOptionRow {
    pub option: &'static CoreOption,
    pub value: OptionValue,
    pub can_reset: bool,
    pub problem: Option<String>,
    pub pending_restart: bool,
}
