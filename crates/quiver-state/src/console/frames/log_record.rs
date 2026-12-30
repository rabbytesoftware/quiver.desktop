use super::{LogField, LogLevel};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LogRecord {
    pub seq: u64,
    pub iso: String,
    pub level: LogLevel,
    pub component: String,
    pub msg: String,
    pub fields: Vec<LogField>,
}
