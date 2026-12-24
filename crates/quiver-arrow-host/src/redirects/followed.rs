use crate::message::ArrowResponse;

pub(crate) struct Followed {
    pub method: String,
    pub address: String,
    pub answer: ArrowResponse,
}
