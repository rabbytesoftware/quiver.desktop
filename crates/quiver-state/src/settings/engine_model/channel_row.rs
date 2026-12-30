use crate::domain::{ArrowChannel, ArrowEntry};
use crate::namespace::selector_of;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ChannelRow {
    pub channel: Option<String>,
    pub is_pending: bool,
    pub can_reset: bool,
    pub problem: Option<String>,
}

impl ChannelRow {
    pub fn followed(
        &self,
        row: Option<&ArrowEntry>,
        channels: &[ArrowChannel],
    ) -> Option<String> {
        if self.is_pending {
            return self.channel.clone();
        }
        let selector = row.map(|row| selector_of(&row.namespace));
        let is_channel = |name: &&str| channels.iter().any(|channel| channel.name == **name);
        let followed = selector.filter(is_channel).map(str::to_owned);
        followed.or_else(|| self.channel.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ChannelKind;

    fn channel(name: &str) -> ArrowChannel {
        ArrowChannel {
            name: name.into(),
            kind: ChannelKind::Ordered,
            latest: "v2".into(),
            count: None,
            members: None,
        }
    }

    #[test]
    fn the_setting_shows_the_channel_of_the_row_until_it_waits_for_a_restart() {
        let row = |selector: &str| ArrowEntry {
            namespace: format!("github.com/rabbytesoftware/quiver.core@{selector}"),
            ..ArrowEntry::default()
        };
        let channels = [channel("stable"), channel("beta")];
        for (is_pending, row, wanted) in [
            (false, Some(row("beta")), "beta"),
            (false, Some(row("v1")), "stable"),
            (false, None, "stable"),
            (true, Some(row("beta")), "stable"),
        ] {
            let setting = ChannelRow {
                channel: Some("stable".into()),
                is_pending,
                can_reset: false,
                problem: None,
            };
            let followed = setting.followed(row.as_ref(), &channels);
            assert_eq!(followed.as_deref(), Some(wanted), "{is_pending} {row:?}");
        }
    }
}
