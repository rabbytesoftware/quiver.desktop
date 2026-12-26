use quiver_core_client::NewRoute;

use crate::i18n::{en::nav, Key};
use crate::queries::Host;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Discover,
    Library,
    Downloads,
}

impl Mode {
    pub const ALL: [Self; 3] = [Self::Discover, Self::Library, Self::Downloads];

    pub fn label(self) -> Key {
        match self {
            Self::Discover => nav::DISCOVER,
            Self::Library => nav::LIBRARY,
            Self::Downloads => nav::DOWNLOADS,
        }
    }

    pub fn offered_by(host: &Host) -> Vec<Self> {
        let is_offered = |mode: &Self| match mode {
            Self::Discover | Self::Library => true,
            Self::Downloads => host.supports(NewRoute::Downloads),
        };
        Self::ALL.into_iter().filter(is_offered).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::core_api::FakeCoreApi;

    #[tokio::test]
    async fn a_host_known_to_have_no_downloads_offers_no_tab_for_them() {
        let host = Host::new(Arc::new(FakeCoreApi::new()), Arc::default());
        assert_eq!(Mode::offered_by(&host), Mode::ALL);
        host.lose(NewRoute::Downloads).await;
        assert_eq!(Mode::offered_by(&host), [Mode::Discover, Mode::Library]);
        host.connect(&host.id());
        assert_eq!(Mode::offered_by(&host), Mode::ALL);
    }
}
