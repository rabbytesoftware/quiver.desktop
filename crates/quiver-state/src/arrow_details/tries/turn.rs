use super::clicks::{Clicks, LaterClicks};

pub(in crate::arrow_details) struct Turn {
    pub(super) clicks: Clicks,
    pub(super) host: String,
    pub(super) arrow: String,
    pub(in crate::arrow_details) later: LaterClicks,
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.clicks.end(&self.host, &self.arrow, &self.later);
    }
}
