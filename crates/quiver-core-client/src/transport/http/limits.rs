use std::time::Duration;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Limits {
    pub connect: Duration,
    pub request: Duration,
}

pub(crate) const SHIPPED: Limits = Limits {
    connect: Duration::from_secs(10),
    request: Duration::from_secs(330),
};
