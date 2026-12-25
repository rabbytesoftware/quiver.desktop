const FOLDER: &str = "QUIVER_DEMO_PICTURES";
const NOT_THERE: &str = "demo";
const WITH_PICTURES: [&str; 4] = ["minecraft", "terraria-server", "caddy", "game-servers"];

pub fn banner_of(slug: &str) -> Option<String> {
    picture_of(slug, "banner")
}

pub fn icon_of(slug: &str) -> Option<String> {
    picture_of(slug, "icon")
}

pub fn banner_or_a_missing_one(slug: &str) -> String {
    banner_of(slug).unwrap_or_else(|| NOT_THERE.into())
}

fn picture_of(
    slug: &str,
    kind: &str,
) -> Option<String> {
    if !WITH_PICTURES.contains(&slug) {
        return None;
    }
    let folder = std::env::var(FOLDER).ok()?;
    Some(format!("{folder}/{slug}-{kind}.svg"))
}
