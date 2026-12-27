use std::collections::{HashMap, HashSet};

use quiver_theme::art::ArtGround;
use quiver_theme::Color;

use super::named_art::hue_of;
use super::reading::Reading;
use super::{ArtColors, NamedArt, PageArt, ShownArt};

#[derive(Debug, Default)]
pub struct ArtCache {
    readings: HashMap<String, Reading>,
    unreadable: HashSet<String>,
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
        pictures.filter(|picture| !self.is_asked(picture)).collect()
    }

    pub fn is_asked(
        &self,
        picture: &str,
    ) -> bool {
        self.readings.contains_key(picture)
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
        match measured {
            Some(_) => self.unreadable.remove(picture),
            None => self.unreadable.insert(picture.to_owned()),
        };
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

    pub fn ground(
        &self,
        hue: f32,
        icon: Option<&str>,
    ) -> ArtGround {
        if let Some(tone) = icon.and_then(|icon| self.colors(icon)?.tone) {
            return ArtGround::OfIcon(tone);
        }
        if let Some(shown) = self.icon_of(hue, icon) {
            return shown.ground();
        }
        if icon.is_some_and(|icon| self.unreadable.contains(icon)) {
            return ArtGround::OfHue(hue);
        }
        ArtGround::Neutral
    }

    fn icon_of(
        &self,
        hue: f32,
        icon: Option<&str>,
    ) -> Option<ShownArt> {
        if icon.is_some_and(|icon| self.is_waiting(icon)) {
            return None;
        }
        let Some(colors) = icon.and_then(|icon| self.colors(icon)) else {
            return Some(ShownArt::NoPicture { hue });
        };
        Some(colors.dominant.map_or(ShownArt::Grey, ShownArt::Colored))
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
        let banner = art.banner.as_deref();
        if banner.is_some_and(|banner| self.is_waiting(banner)) {
            return None;
        }
        let shown = self.icon_of(hue_of(&art.namespace), art.icon.as_deref())?;
        let is_banner_read = banner.is_some_and(|banner| self.colors(banner).is_some());
        match shown {
            ShownArt::NoPicture { .. } if is_banner_read => Some(ShownArt::Grey),
            shown => Some(shown),
        }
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
        tone: None,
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
    fn drawn_art_wears_its_icon_as_the_window_does() {
        const HUE: f32 = 20.0;
        let blue = ArtColors {
            dominant: Some(BLUE),
            ..GREY
        };
        let mut cache = ArtCache::default();
        let drawn = |cache: &ArtCache| cache.ground(HUE, Some("icon"));
        assert_eq!(cache.ground(HUE, None), ArtGround::OfHue(HUE), "no icon");
        assert_eq!(drawn(&cache), ArtGround::Neutral, "not asked");
        cache.mark_asked("icon");
        assert_eq!(drawn(&cache), ArtGround::Neutral, "on its way");
        cache.keep("icon", None);
        assert_eq!(drawn(&cache), ArtGround::OfHue(HUE), "unreadable");
        cache.forget_failed();
        cache.mark_asked("icon");
        assert_eq!(drawn(&cache), ArtGround::OfHue(HUE), "asked again");
        cache.keep("icon", Some(GREY));
        assert_eq!(drawn(&cache), ArtGround::Neutral, "a white icon");
        let black = ArtColors {
            tone: Some(Color::BLACK),
            ..GREY
        };
        cache.keep("icon", Some(black));
        assert_eq!(
            drawn(&cache),
            ArtGround::OfIcon(Color::BLACK),
            "a black icon"
        );
        cache.keep("icon", Some(blue));
        assert_eq!(drawn(&cache), ArtGround::OfIcon(BLUE), "a blue icon");
        let page = NamedArt::Shown(PageArt {
            banner: None,
            ..art()
        });
        assert_eq!(cache.shown(&page), Some(ShownArt::Colored(BLUE)));
        cache.keep("icon", Some(black));
        assert_eq!(cache.shown(&page), Some(ShownArt::Grey), "the window");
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
