const PICTURES: &str = "QUIVER_DEMO_PICTURES";
const NOT_THERE: &str = "demo";
const WITH_A_BANNER: [&str; 2] = ["minecraft", "game-servers"];
const WITH_AN_ICON: [&str; 2] = ["minecraft", "game-servers"];

pub fn banner_of(slug: &str) -> Option<String> {
    let is_pictured = WITH_A_BANNER.contains(&slug);
    is_pictured.then(|| served(slug, "banner").unwrap_or_else(|| NOT_THERE.into()))
}

pub fn icon_of(slug: &str) -> Option<String> {
    let is_pictured = WITH_AN_ICON.contains(&slug);
    is_pictured.then(|| served(slug, "icon"))?
}

fn served(
    slug: &str,
    part: &str,
) -> Option<String> {
    let address = std::env::var(PICTURES).ok()?;
    Some(format!("{address}/{slug}-{part}.svg"))
}
