use crate::message::ArrowResponse;

pub(crate) struct Followed {
    pub address: String,
    pub answer: ArrowResponse,
}
