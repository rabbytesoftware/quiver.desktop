use super::channels::Channels;

pub struct Subscription {
    pub(super) channels: Channels,
    pub(super) endpoint: String,
    pub(super) listener: u64,
}

impl Subscription {
    pub fn unsubscribe(self) {
        drop(self);
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        self.channels.leave(&self.endpoint, self.listener);
    }
}
