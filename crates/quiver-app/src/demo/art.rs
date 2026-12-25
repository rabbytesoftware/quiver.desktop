const PICTURES: &str = "QUIVER_DEMO_PICTURES";
const NO_PICTURE: &str = "demo";

pub(super) fn icon() -> Option<String> {
    Some(format!("{}/icon.png", served_at()?))
}

pub(super) fn banner() -> String {
    match served_at() {
        Some(address) => format!("{address}/banner.png"),
        None => NO_PICTURE.into(),
    }
}

fn served_at() -> Option<String> {
    std::env::var(PICTURES).ok()
}
