use crate::arrow_details::invoke::StartRequest;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Place {
    pub host: String,
    pub arrow: String,
}

impl Place {
    pub fn new(
        host: &str,
        arrow: &str,
    ) -> Self {
        Self {
            host: host.into(),
            arrow: arrow.into(),
        }
    }

    pub fn of(request: &StartRequest) -> Self {
        Self::new(&request.host, &request.namespace)
    }
}
