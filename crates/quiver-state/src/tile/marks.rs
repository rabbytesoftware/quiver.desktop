mod platform_family;
mod platform_mark;
mod tile_corner;

use crate::domain::{ArrowEntry, Extends, InferenceConfidence, SearchEntry};
use crate::namespace::bare_namespace;

pub use platform_family::PlatformFamily;
pub use platform_mark::PlatformMark;
pub use tile_corner::TileCorner;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub extends: Option<Extends>,
    pub compatible_os: Vec<String>,
    pub stars: Option<u64>,
    pub level: Option<InferenceConfidence>,
}

impl From<&ArrowEntry> for Marks {
    fn from(entry: &ArrowEntry) -> Self {
        Self {
            extends: entry.extends.clone(),
            compatible_os: entry.compatible_os.clone(),
            stars: entry.stars,
            level: entry.host_confidence,
        }
    }
}

impl From<&SearchEntry> for Marks {
    fn from(entry: &SearchEntry) -> Self {
        Self {
            extends: entry.extends.clone(),
            compatible_os: entry.compatible_os.clone(),
            stars: entry.stars,
            level: entry.host_confidence,
        }
    }
}

impl Marks {
    pub fn platforms(
        &self,
        host_platform: Option<&str>,
    ) -> Vec<PlatformMark> {
        PlatformFamily::ALL
            .into_iter()
            .filter(|family| self.compatible_os.iter().any(|os| family.builds(os)))
            .map(|family| PlatformMark {
                family,
                is_host: host_platform.is_some_and(|platform| family.builds(platform)),
            })
            .collect()
    }

    pub fn corner(
        &self,
        page_of: Option<&str>,
        host_platform: Option<&str>,
    ) -> TileCorner {
        let on_parents_page =
            |extends: &&Extends| page_of.map(bare_namespace) == Some(extends.namespace.as_str());
        match self.extends.as_ref().filter(|e| !on_parents_page(e)) {
            Some(extension) => TileCorner::Extension(extension.clone()),
            None => TileCorner::Platforms(self.platforms(host_platform)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jira() -> Marks {
        Marks {
            extends: Some(Extends {
                namespace: "github.com/char2cs/crowbar".into(),
                extension_type: "extension".into(),
            }),
            compatible_os: vec!["darwin/arm64".into(), "linux/amd64".into()],
            stars: Some(0),
            level: Some(InferenceConfidence::High),
        }
    }

    #[test]
    fn a_row_and_a_result_carry_the_same_marks_and_an_unknown_number_stays_unknown() {
        for stars in [Some(0), None] {
            let marks = Marks { stars, ..jira() };
            let row = ArrowEntry {
                extends: marks.extends.clone(),
                compatible_os: marks.compatible_os.clone(),
                stars,
                host_confidence: marks.level,
                ..ArrowEntry::default()
            };
            let found = SearchEntry {
                extends: marks.extends.clone(),
                compatible_os: marks.compatible_os.clone(),
                stars,
                host_confidence: marks.level,
                ..SearchEntry::default()
            };
            assert_eq!(
                [Marks::from(&row), Marks::from(&found)],
                [marks.clone(), marks]
            );
        }
    }

    #[test]
    fn the_platform_of_the_host_is_marked_when_it_is_known() {
        let mark = |family, is_host| PlatformMark { family, is_host };
        for (host, linux, mac) in [
            (Some("darwin/arm64"), false, true),
            (Some("linux/arm64"), true, false),
            (None, false, false),
        ] {
            assert_eq!(
                jira().platforms(host),
                [
                    mark(PlatformFamily::Linux, linux),
                    mark(PlatformFamily::MacOs, mac)
                ],
                "{host:?}"
            );
        }
    }

    #[test]
    fn an_extension_shows_its_app_except_on_the_page_of_that_app() {
        let app = TileCorner::Extension(jira().extends.unwrap());
        let platforms = TileCorner::Platforms(jira().platforms(None));
        for (page_of, expected) in [
            (None, &app),
            (Some("github.com/other/app"), &app),
            (Some("github.com/char2cs/crowbar@stable"), &platforms),
        ] {
            assert_eq!(&jira().corner(page_of, None), expected, "{page_of:?}");
        }
    }
}
