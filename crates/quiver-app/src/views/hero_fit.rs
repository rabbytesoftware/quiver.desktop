use gpui::prelude::*;
use gpui::{div, px, AnyElement, SharedString};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::TileArt;

pub const BANNER_W: f32 = 440.0;
pub const BANNER_H: f32 = 218.0;
const BANNER_BESIDE_MIN_VIEWPORT: f32 = 1024.;
const MIN_TEXT: f32 = 300.;
const BANNER_GAP: f32 = 12.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub content: f32,
    pub banner_beside: bool,
}

impl Fit {
    pub fn at(
        viewport: f32,
        sidebar: f32,
        padding: f32,
    ) -> Self {
        let content = (viewport - sidebar - padding).max(0.);
        Self {
            content,
            banner_beside: viewport >= BANNER_BESIDE_MIN_VIEWPORT
                && content >= BANNER_W + BANNER_GAP + MIN_TEXT,
        }
    }
}

pub fn banner_art(
    probe_id: &'static str,
    card: &TileArt,
    w: f32,
    image: Option<&str>,
    icon: Option<&SharedString>,
) -> AnyElement {
    let height = w * BANNER_H / BANNER_W;
    let art = card
        .clone()
        .banner(image.map(|url| url.to_owned().into()))
        .icon(icon.cloned());
    div()
        .relative()
        .flex_none()
        .w(px(w))
        .h(px(height))
        .child(art)
        .child(probe(probe_id, Kind::Other, "banner", true, ""))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_window_puts_the_banner_beside_the_text() {
        let fit = Fit::at(1600., 245., 104.);
        assert!(fit.banner_beside);
        assert_eq!(fit.content, 1251.);
    }

    #[test]
    fn a_window_under_1024_stacks_the_banner_above() {
        assert!(!Fit::at(1000., 0., 104.).banner_beside);
    }

    #[test]
    fn a_wide_window_with_a_wide_sidebar_still_stacks_when_the_text_would_be_squeezed() {
        let fit = Fit::at(1208., 440., 64.);
        assert_eq!(fit.content, 704.);
        assert!(
            !fit.banner_beside,
            "704 px cannot hold 440 of banner and 300 of text"
        );
    }

    #[test]
    fn content_never_goes_negative() {
        assert_eq!(Fit::at(100., 245., 104.).content, 0.);
    }
}
