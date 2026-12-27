use super::PageArt;
use crate::domain::ArrowEntry;
use crate::namespace::is_row_of;
use crate::tile::hue_for;

const TURN: u16 = 360;

#[derive(Debug, Clone, Default, PartialEq)]
pub enum NamedArt {
    #[default]
    Nothing,
    Opened(PageArt),
    Shown(PageArt),
}

impl NamedArt {
    pub fn of_arrow(
        namespace: &str,
        library: &[ArrowEntry],
    ) -> Option<Self> {
        let entry = library
            .iter()
            .find(|entry| is_row_of(&entry.namespace, namespace))?;
        Some(Self::Opened(PageArt {
            namespace: namespace.to_owned(),
            banner: entry.banner.clone(),
            icon: entry.icon.clone(),
        }))
    }

    pub fn of_collection(
        namespace: &str,
        [banner, icon]: [Option<&str>; 2],
    ) -> Self {
        let named =
            |picture: Option<&str>| picture.filter(|url| !url.is_empty()).map(str::to_owned);
        Self::Shown(PageArt {
            namespace: namespace.to_owned(),
            banner: named(banner),
            icon: named(icon),
        })
    }
}

pub(super) fn hue_of(namespace: &str) -> f32 {
    f32::from(hue_for(namespace) % TURN)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ArrowState;

    fn row(namespace: &str) -> ArrowEntry {
        ArrowEntry {
            namespace: namespace.into(),
            icon: Some(format!("{namespace}/icon")),
            state: ArrowState::Ready,
            ..ArrowEntry::default()
        }
    }

    #[test]
    fn a_collection_names_the_pictures_it_has() {
        let namespace = "github.com/a/collection";
        let named = |[banner, icon]: [Option<&str>; 2]| {
            NamedArt::Shown(PageArt {
                namespace: namespace.into(),
                banner: banner.map(Into::into),
                icon: icon.map(Into::into),
            })
        };
        for (pictures, wanted) in [
            ([Some("wide"), Some("small")], [Some("wide"), Some("small")]),
            ([Some(""), Some("small")], [None, Some("small")]),
            ([None, Some("")], [None, None]),
        ] {
            let art = NamedArt::of_collection(namespace, pictures);
            assert_eq!(art, named(wanted), "{pictures:?}");
        }
    }

    #[test]
    fn an_arrow_names_the_art_of_its_own_version() {
        let library = [row("github.com/a/b@stable"), row("github.com/a/b@v2")];
        let opened = |namespace: &str, icon: &str| {
            Some(NamedArt::Opened(PageArt {
                namespace: namespace.into(),
                banner: None,
                icon: Some(icon.into()),
            }))
        };
        let cases = [
            (
                "github.com/a/b@v2",
                opened("github.com/a/b@v2", "github.com/a/b@v2/icon"),
            ),
            (
                "github.com/a/b",
                opened("github.com/a/b", "github.com/a/b@stable/icon"),
            ),
            ("github.com/a/b@v3", None),
        ];
        for (namespace, wanted) in cases {
            assert_eq!(NamedArt::of_arrow(namespace, &library), wanted);
        }
    }
}
