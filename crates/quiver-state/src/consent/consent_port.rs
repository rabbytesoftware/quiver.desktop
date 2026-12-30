use crate::domain::PortProtocol;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsentPort {
    pub name: String,
    pub protocol: Option<PortProtocol>,
}
