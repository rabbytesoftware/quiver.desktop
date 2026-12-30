use super::{BuildChannel, BuildDescriptor};

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct DesktopStamp {
    pub channel: String,
    pub label: Option<String>,
    pub built_at_ms: Option<i64>,
}

impl From<DesktopStamp> for BuildDescriptor {
    fn from(stamp: DesktopStamp) -> Self {
        let label = stamp.label.as_deref().unwrap_or_default();
        Self {
            channel: BuildChannel::of(&stamp.channel, label),
            version: stamp.label,
            built_at_ms: stamp.built_at_ms,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stamp_tells_the_channel_the_label_and_the_time() {
        let stamp = DesktopStamp {
            channel: "beta".into(),
            label: Some("beta-26.5-4".into()),
            built_at_ms: Some(1),
        };
        let expected = BuildDescriptor {
            channel: BuildChannel::Beta,
            version: Some("beta-26.5-4".into()),
            built_at_ms: Some(1),
        };
        assert_eq!(BuildDescriptor::from(stamp), expected);
        let unstamped = BuildDescriptor::from(DesktopStamp::default());
        assert_eq!(unstamped.channel, BuildChannel::Dev);
    }
}
