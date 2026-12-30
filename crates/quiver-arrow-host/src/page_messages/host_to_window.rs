use super::{PageBounds, ProtocolResponse};

#[derive(Debug, Clone, PartialEq)]
pub enum HostToWindow {
    Reload,
    Bounds(PageBounds),
    Focus,
    ProtocolResponse(ProtocolResponse),
    Deliver { json: String },
}
