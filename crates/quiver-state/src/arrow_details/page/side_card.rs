use super::{PageLink, PortLine, Requirement};
use crate::arrow_details::inference::{build_match, BuildMatch};
use crate::arrow_details::release_variables::is_self_arrow;
use crate::domain::{
    is_inferred, is_quiver_core, is_quiver_own_component, ArrowCredit, ArrowDetail,
};
use crate::namespace::bare_namespace;
use crate::tile::PlatformMark;

const CORE_LINK: &str = "github.com/rabbytesoftware/quiver.core";

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SideCard {
    pub has_version_pickers: bool,
    pub has_own_versions: bool,
    pub only_channels: bool,
    pub build_match: Option<BuildMatch>,
    pub maintainers: Vec<ArrowCredit>,
    pub ports: Vec<PortLine>,
    pub requirements: Vec<Requirement>,
    pub platforms: Vec<PlatformMark>,
    pub links: Vec<PageLink>,
}

fn links(detail: &ArrowDetail) -> Vec<PageLink> {
    let own = PageLink::to(bare_namespace(&detail.namespace));
    let core = is_self_arrow(&detail.namespace)
        .then(|| PageLink::to(CORE_LINK))
        .flatten();
    let site = PageLink::to(&detail.url);
    let mut links: Vec<PageLink> = Vec::new();
    for link in [own, core, site].into_iter().flatten() {
        if links.iter().all(|known| known.label != link.label) {
            links.push(link);
        }
    }
    links
}

impl SideCard {
    pub fn of(
        detail: &ArrowDetail,
        platform: &str,
    ) -> Self {
        let is_own = is_quiver_own_component(&detail.namespace);
        let maintainers = match is_inferred(detail.origin) {
            true => Vec::new(),
            false => detail.maintainers.clone(),
        };
        let compatible: Vec<String> = detail
            .targets
            .iter()
            .map(|target| target.platform.clone())
            .collect();
        Self {
            has_version_pickers: !detail.user_installed && !detail.channels.is_empty(),
            has_own_versions: is_own,
            only_channels: is_quiver_core(&detail.namespace),
            build_match: build_match(detail, Some(platform)),
            maintainers,
            ports: detail
                .netbridge
                .iter()
                .map(|port| PortLine {
                    name: port.name.clone(),
                    number: port.default,
                })
                .collect(),
            requirements: Requirement::all_of(detail, platform),
            platforms: PlatformMark::all_of(&compatible, Some(platform)),
            links: links(detail),
        }
    }
}
