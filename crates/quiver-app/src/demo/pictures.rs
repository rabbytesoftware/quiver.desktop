const PICTURES: &str = "QUIVER_DEMO_PICTURES";
const NOT_THERE: &str = "demo";

pub fn banner() -> String {
    served("quiver-banner.svg").unwrap_or_else(|| NOT_THERE.into())
}

pub fn icon() -> Option<String> {
    served("quiver-icon.svg")
}

fn served(file: &str) -> Option<String> {
    let folder = std::env::var(PICTURES).ok()?;
    Some(format!("{folder}/{file}"))
}
