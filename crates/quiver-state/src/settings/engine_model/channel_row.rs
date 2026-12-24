#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ChannelRow {
    pub channel: Option<String>,
    pub can_reset: bool,
    pub problem: Option<String>,
}
