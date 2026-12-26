use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

use crate::pictures::dot_pattern::DotPattern;
use crate::pictures::icon_name::IconName;
use crate::pictures::shipped_picture::ShippedPicture;
use crate::spinners::dot_mask;

pub fn assets() -> impl AssetSource {
    Assets
}

struct Assets;

impl AssetSource for Assets {
    fn load(
        &self,
        path: &str,
    ) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(svg) = dot_mask::svg(path) {
            return Ok(Some(Cow::Owned(svg.into_bytes())));
        }
        let pattern = DotPattern::ALL
            .iter()
            .find(|pattern| pattern.path() == path);
        if let Some(pattern) = pattern {
            return Ok(Some(Cow::Borrowed(pattern.bytes())));
        }
        let shipped = ShippedPicture::ALL
            .iter()
            .find(|picture| picture.path() == path);
        if let Some(picture) = shipped {
            return Ok(Some(Cow::Borrowed(picture.bytes())));
        }
        let found = IconName::ALL.iter().find(|name| name.path() == path);
        Ok(found.map(|name| Cow::Borrowed(name.bytes())))
    }

    fn list(
        &self,
        path: &str,
    ) -> Result<Vec<SharedString>> {
        let names = IconName::ALL.iter().map(|name| name.path());
        Ok(names
            .filter(|listed| listed.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spinners::dot_mask::DotMask;

    fn is_served(path: &str) -> bool {
        let found = assets().load(path).unwrap();
        found.is_some_and(|svg| svg.starts_with(b"<svg"))
    }

    #[test]
    fn icons_dots_and_the_patterns_are_served_and_nothing_else() {
        assert!(is_served(IconName::Gear.path()));
        assert!(is_served(&DotMask::default().path()));
        assert!(DotPattern::ALL
            .iter()
            .all(|pattern| is_served(pattern.path())));
        assert!(ShippedPicture::ALL
            .iter()
            .all(|picture| is_served(picture.path())));
        assert!(!is_served("icons/regular/nope.svg"));
        assert!(!is_served("dots/nope.svg"));
    }

    #[test]
    fn a_listing_keeps_to_its_prefix() {
        let filled = assets().list("icons/fill/").unwrap();
        assert!(!filled.is_empty());
        assert!(filled.iter().all(|path| path.starts_with("icons/fill/")));
    }
}
