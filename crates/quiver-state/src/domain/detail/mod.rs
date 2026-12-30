mod arrow_channel;
mod arrow_credit;
mod arrow_dependency;
mod arrow_detail;
mod arrow_media;
mod arrow_port;
mod arrow_variable;
mod available_version;
mod channel_kind;
mod dependency_type;
mod port_protocol;
mod selector_kind;
mod variable_type;

pub use arrow_channel::ArrowChannel;
pub use arrow_credit::ArrowCredit;
pub use arrow_dependency::ArrowDependency;
pub use arrow_detail::ArrowDetail;
pub use arrow_media::ArrowMedia;
pub use arrow_port::ArrowPort;
pub use arrow_variable::ArrowVariable;
pub use available_version::AvailableVersion;
pub use channel_kind::ChannelKind;
pub use dependency_type::DependencyType;
pub use port_protocol::PortProtocol;
pub use selector_kind::SelectorKind;
pub use variable_type::VariableType;

pub fn parse_selector_kind(value: Option<&str>) -> SelectorKind {
    match value {
        Some("channel") => SelectorKind::Channel,
        Some("constraint") => SelectorKind::Constraint,
        Some("commit") => SelectorKind::Commit,
        _ => SelectorKind::Pin,
    }
}
