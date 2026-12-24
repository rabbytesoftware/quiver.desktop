use std::collections::HashMap;

use super::{ArtColors, PageArt, ShownArt};
use crate::tile::hue_for;

const TURN: u16 = 360;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Reading {
    Asked,
    Failed,
    Measured(ArtColors),
}

#[derive(Debug, Default)]
pub struct ArtCache {
    readings: HashMap<String, Reading>,
}

impl ArtCache {
    pub fn ask(
        &mut self,
        picture: &str,
    ) -> bool {
        if self.readings.contains_key(picture) {
            return false;
        }
        self.readings.insert(picture.to_owned(), Reading::Asked);
        true
    }

    pub fn keep(
        &mut self,
        picture: &str,
        measured: Option<ArtColors>,
    ) {
        let reading = measured.map_or(Reading::Failed, Reading::Measured);
        self.readings.insert(picture.to_owned(), reading);
    }

    pub fn colors(
        &self,
        picture: &str,
    ) -> Option<ArtColors> {
        match self.readings.get(picture)? {
            Reading::Measured(colors) => Some(*colors),
            Reading::Asked | Reading::Failed => None,
        }
    }

    pub fn shown(
        &self,
        art: &PageArt,
    ) -> Option<ShownArt> {
        let pictures = [art.banner.as_deref(), art.icon.as_deref()];
        if pictures.into_iter().flatten().any(|it| self.is_waiting(it)) {
            return None;
        }
        let [banner, icon] = pictures.map(|picture| self.colors(picture?));
        if banner.is_none() && icon.is_none() {
            let hue = f32::from(hue_for(&art.namespace) % TURN);
            return Some(ShownArt::NoPicture { hue });
        }
        let edge = banner.and_then(|colors| colors.edge);
        let color = edge.or_else(|| icon.and_then(|colors| colors.dominant));
        Some(color.map_or(ShownArt::Grey, ShownArt::Colored))
    }

    fn is_waiting(
        &self,
        picture: &str,
    ) -> bool {
        matches!(self.readings.get(picture), None | Some(Reading::Asked))
    }
}

#[cfg(test)]
mod tests {
    use quiver_theme::Color;

    use super::*;

    const RED: Color = Color::rgba(1.0, 0.0, 0.0, 1.0);
    const BLUE: Color = Color::rgba(0.0, 0.0, 1.0, 1.0);
    const GREY: ArtColors = ArtColors {
        surface: None,
        edge: None,
        dominant: None,
    };

    fn art() -> PageArt {
        PageArt {
            namespace: "github.com/a/b".into(),
            banner: Some("banner".into()),
            icon: Some("icon".into()),
        }
    }

    fn shown(
        banner: Option<ArtColors>,
        icon: Option<ArtColors>,
    ) -> Option<ShownArt> {
        let mut cache = ArtCache::default();
        cache.keep("banner", banner);
        cache.keep("icon", icon);
        cache.shown(&art())
    }

    #[test]
    fn a_picture_is_asked_for_once() {
        let mut cache = ArtCache::default();
        assert!(cache.ask("banner"));
        assert!(!cache.ask("banner"), "on its way");
        cache.keep("banner", Some(GREY));
        assert!(!cache.ask("banner"), "kept");
        assert_eq!(cache.colors("banner"), Some(GREY));
    }

    #[test]
    fn the_banner_s_edge_leads_and_the_icon_stands_in() {
        let edged = ArtColors {
            edge: Some(RED),
            ..GREY
        };
        let blue = ArtColors {
            dominant: Some(BLUE),
            ..GREY
        };
        let hue = f32::from(hue_for("github.com/a/b") % TURN);
        let cases = [
            (Some(edged), Some(blue), ShownArt::Colored(RED)),
            (Some(GREY), Some(blue), ShownArt::Colored(BLUE)),
            (None, Some(blue), ShownArt::Colored(BLUE)),
            (Some(GREY), None, ShownArt::Grey),
            (None, None, ShownArt::NoPicture { hue }),
        ];
        for (banner, icon, wanted) in cases {
            assert_eq!(shown(banner, icon), Some(wanted), "{banner:?} {icon:?}");
        }
    }

    #[test]
    fn nothing_is_said_until_both_pictures_are_read() {
        let mut cache = ArtCache::default();
        assert_eq!(cache.shown(&art()), None, "not asked");
        cache.keep("banner", Some(GREY));
        cache.ask("icon");
        assert_eq!(cache.shown(&art()), None, "on its way");
    }
}
