const PICTURES: &str = "QUIVER_DEMO_PICTURES";
const PICTURES_BY_NAME: &str = "QUIVER_DEMO_PICTURES_BY_NAME";
const NO_PICTURE: &str = "demo";
const WITH_THEIR_OWN: [&str; 4] = ["minecraft", "terraria-server", "caddy", "game-servers"];

pub(super) fn own_icon(slug: &str) -> Option<String> {
    own(slug, "icon")
}

pub(super) fn own_banner(slug: &str) -> Option<String> {
    own(slug, "banner")
}

pub(super) fn worn_icon(slug: &str) -> Option<String> {
    let shared_icon = || Some(format!("{}/icon.png", shared()?));
    own_icon(slug).or_else(shared_icon)
}

pub(super) fn worn_banner(slug: &str) -> String {
    let shared_banner = || Some(format!("{}/banner.png", shared()?));
    let banner = own_banner(slug).or_else(shared_banner);
    banner.unwrap_or_else(|| NO_PICTURE.into())
}

fn shared() -> Option<String> {
    std::env::var(PICTURES).ok()
}

fn own(
    slug: &str,
    kind: &str,
) -> Option<String> {
    let address = std::env::var(PICTURES_BY_NAME).ok()?;
    let has_one = WITH_THEIR_OWN.contains(&slug);
    has_one.then(|| format!("{address}/{slug}-{kind}.svg"))
}
