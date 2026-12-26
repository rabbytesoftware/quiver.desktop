use std::collections::HashMap;

use quiver_theme::Color;

use super::named_art::hue_of;
use super::reading::Reading;
use super::{ArtColors, NamedArt, PageArt, ShownArt};

#[derive(Debug, Default)]
pub struct ArtCache {
    readings: HashMap<String, Reading>,
    opened: Option<PageArt>,
}

impl ArtCache {
    pub fn remember_opened(
        &mut self,
        named: &NamedArt,
    ) {
        if let NamedArt::Opened(art) = named {
            self.opened = Some(art.clone());
        }
    }

    pub fn unread(
        &self,
        named: &NamedArt,
    ) -> Vec<String> {
        let Some(art) = self.art(named) else {
            return Vec::new();
        };
        let pictures = [art.banner.clone(), art.icon.clone()].into_iter().flatten();
        pictures
            .filter(|picture| !self.readings.contains_key(picture))
            .collect()
    }

    pub fn mark_asked(
        &mut self,
        picture: &str,
    ) {
        self.readings.insert(picture.to_owned(), Reading::Asked);
    }

    pub fn keep(
        &mut self,
        picture: &str,
        measured: Option<ArtColors>,
    ) {
        let reading = measured.map_or(Reading::Failed, Reading::Measured);
        self.readings.insert(picture.to_owned(), reading);
    }

    pub fn forget_failed(&mut self) {
        self.readings
            .retain(|_, reading| *reading != Reading::Failed);
    }

    pub fn shown(
        &self,
        named: &NamedArt,
    ) -> Option<ShownArt> {
        self.art(named)
            .map_or(Some(ShownArt::Nothing), |art| self.color_of(art))
    }

    fn art<'a>(
        &'a self,
        named: &'a NamedArt,
    ) -> Option<&'a PageArt> {
        match named {
            NamedArt::Opened(art) | NamedArt::Shown(art) => Some(art),
            NamedArt::Nothing => self.opened.as_ref(),
        }
    }

    fn color_of(
        &self,
        art: &PageArt,
    ) -> Option<ShownArt> {
        if let Some(edge) = self.edge_of(art) {
            return Some(ShownArt::Colored(edge));
        }
        let pictures = [art.banner.as_deref(), art.icon.as_deref()];
        if pictures.into_iter().flatten().any(|it| self.is_waiting(it)) {
            return None;
        }
        let [banner, icon] = pictures.map(|picture| self.colors(picture?));
        if banner.is_none() && icon.is_none() {
            let hue = hue_of(&art.namespace);
            return Some(ShownArt::NoPicture { hue });
        }
        let color = icon.and_then(|colors| colors.dominant);
        Some(color.map_or(ShownArt::Grey, ShownArt::Colored))
    }

    fn edge_of(
        &self,
        art: &PageArt,
    ) -> Option<Color> {
        self.colors(art.banner.as_deref()?)?.edge
    }

    fn colors(
        &self,
        picture: &str,
    ) -> Option<ArtColors> {
        match self.readings.get(picture)? {
            Reading::Measured(colors) => Some(*colors),
            Reading::Asked | Reading::Failed => None,
        }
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
    use super::*;

    const RED: Color = Color::rgba(1.0, 0.0, 0.0, 1.0);
    const BLUE: Color = Color::rgba(0.0, 0.0, 1.0, 1.0);
    const NAMESPACE: &str = "github.com/a/b@stable";
    const GREY: ArtColors = ArtColors {
        surface: None,
        edge: None,
        dominant: None,
    };

    fn art() -> PageArt {
        PageArt {
            namespace: NAMESPACE.into(),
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
        cache.shown(&NamedArt::Shown(art()))
    }

    #[test]
    fn a_picture_is_asked_for_once_and_again_after_it_failed() {
        let mut cache = ArtCache::default();
        let named = NamedArt::Shown(art());
        assert_eq!(cache.unread(&named), ["banner", "icon"]);
        cache.mark_asked("banner");
        cache.mark_asked("icon");
        assert!(cache.unread(&named).is_empty(), "on their way");
        cache.keep("banner", Some(GREY));
        cache.keep("icon", None);
        assert!(cache.unread(&named).is_empty(), "kept");
        cache.forget_failed();
        assert_eq!(cache.unread(&named), ["icon"]);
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
        let hue = hue_of(NAMESPACE);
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
    fn nothing_is_said_until_a_picture_settles_the_colour() {
        let mut cache = ArtCache::default();
        let named = NamedArt::Shown(art());
        assert_eq!(cache.shown(&named), None, "not asked");
        cache.keep("banner", Some(GREY));
        cache.mark_asked("icon");
        assert_eq!(cache.shown(&named), None, "the icon is on its way");
        let edged = ArtColors {
            edge: Some(RED),
            ..GREY
        };
        cache.keep("banner", Some(edged));
        assert_eq!(cache.shown(&named), Some(ShownArt::Colored(RED)));
    }
}
