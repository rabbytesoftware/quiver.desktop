mod accepted_type;
mod extends;
mod marks_book;
mod platform_family;
mod platform_mark;
mod tile_corner;

use crate::domain::{parse_inference_confidence, InferenceConfidence};
use crate::dto::arrow::ArrowListResponseItemDto;
use crate::dto::collection::CollectionArrowDto;
use crate::dto::search::SearchResultDto;
use crate::namespace::bare_namespace;

pub use accepted_type::AcceptedType;
pub use extends::Extends;
pub use marks_book::MarksBook;
pub use platform_family::PlatformFamily;
pub use platform_mark::PlatformMark;
pub use tile_corner::TileCorner;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub extends: Option<Extends>,
    pub accepts: Vec<AcceptedType>,
    pub compatible_os: Vec<String>,
    pub stars: Option<u64>,
    pub level: Option<InferenceConfidence>,
}

impl Marks {
    pub fn of_library_arrow(item: &ArrowListResponseItemDto) -> Self {
        Self {
            extends: Extends::read(item.extends.as_ref()),
            accepts: AcceptedType::read_all(item.accepts.as_deref()),
            compatible_os: item.compatible_os.clone().unwrap_or_default(),
            stars: item.stars,
            level: parse_inference_confidence(item.host_confidence.as_deref()),
        }
    }

    pub fn of_search_result(result: &SearchResultDto) -> Self {
        Self {
            extends: Extends::read(result.extends.as_ref()),
            accepts: AcceptedType::read_all(result.accepts.as_deref()),
            compatible_os: result.compatible_os.clone().unwrap_or_default(),
            stars: result.stars,
            level: parse_inference_confidence(result.host_confidence.as_deref()),
        }
    }

    pub fn of_collection_arrow(arrow: &CollectionArrowDto) -> Self {
        Self {
            extends: Extends::read(arrow.extends.as_ref()),
            accepts: AcceptedType::read_all(arrow.accepts.as_deref()),
            ..Self::default()
        }
    }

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

    const LIST: &str = include_str!("../../tests/fixtures/contract/arrow_list.json");
    const FOUND: &str = include_str!("../../tests/fixtures/contract/search_results.json");

    fn crowbar() -> Marks {
        Marks {
            extends: None,
            accepts: vec![
                AcceptedType {
                    key: "extension".into(),
                    label: "Extension".into(),
                    plural: "Extensions".into(),
                },
                AcceptedType {
                    key: "theme".into(),
                    label: "Theme".into(),
                    plural: "Themes".into(),
                },
            ],
            compatible_os: vec!["darwin/arm64".into(), "linux/amd64".into()],
            stars: Some(1240),
            level: None,
        }
    }

    fn jira() -> Marks {
        Marks {
            extends: Some(Extends {
                namespace: "github.com/char2cs/crowbar".into(),
                extension_type: "extension".into(),
            }),
            compatible_os: vec!["darwin/arm64".into(), "linux/amd64".into()],
            ..Marks::default()
        }
    }

    fn blender() -> Marks {
        Marks {
            compatible_os: vec!["darwin/arm64".into(), "windows/arm64".into()],
            level: Some(InferenceConfidence::High),
            ..Marks::default()
        }
    }

    #[test]
    fn the_library_list_carries_its_marks_and_a_real_zero() {
        let items: Vec<ArrowListResponseItemDto> = serde_json::from_str(LIST).unwrap();
        let read: Vec<Marks> = items.iter().map(Marks::of_library_arrow).collect();
        let blender = Marks {
            stars: Some(0),
            ..blender()
        };
        assert_eq!(read, [crowbar(), jira(), blender]);
    }

    #[test]
    fn a_search_result_leaves_unknown_stars_unknown() {
        let found: Vec<SearchResultDto> = serde_json::from_str(FOUND).unwrap();
        let read: Vec<Marks> = found.iter().map(Marks::of_search_result).collect();
        let jira = Marks {
            stars: Some(57),
            ..jira()
        };
        assert_eq!(read, [crowbar(), jira, blender()]);
    }

    #[test]
    fn a_collection_arrow_says_which_app_it_is_for() {
        let arrow: CollectionArrowDto = serde_json::from_value(serde_json::json!({
            "namespace": "github.com/acme/crowbar-jira@v1",
            "resolved": true,
            "extends": "github.com/char2cs/crowbar",
            "extension_type": "extension",
        }))
        .unwrap();
        assert_eq!(
            Marks::of_collection_arrow(&arrow),
            Marks {
                extends: jira().extends,
                ..Marks::default()
            }
        );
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
                crowbar().platforms(host),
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

    #[test]
    fn marks_are_found_by_namespace_whatever_the_version() {
        let mut book = MarksBook::default();
        book.record("github.com/char2cs/crowbar@stable", crowbar());
        assert_eq!(book.of("github.com/char2cs/crowbar"), Some(&crowbar()));
        assert_eq!(book.of("github.com/char2cs/other"), None);
    }
}
