use crate::asset::ReleaseAsset;
use crate::checksum::SHA256_DIGITS;
use crate::{Error, Result};

const ITEM: &str = "<li";
const DIGEST_KIND: &str = "sha256:";

pub(crate) fn percent_decode(segment: &str) -> String {
    let mut out = Vec::with_capacity(segment.len());
    let mut rest = segment.as_bytes();
    while let [first, after @ ..] = rest {
        let (byte, left) = escaped_byte(rest).unwrap_or((*first, after));
        out.push(byte);
        rest = left;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn escaped_byte(text: &[u8]) -> Option<(u8, &[u8])> {
    let [b'%', high, low, rest @ ..] = text else {
        return None;
    };
    let digits = [*high, *low];
    let hex = std::str::from_utf8(&digits).ok()?;
    let byte = u8::from_str_radix(hex, 16).ok()?;
    Some((byte, rest))
}

fn last_digest(text: &str) -> Option<String> {
    let after_kinds = text.split(DIGEST_KIND).skip(1);
    let digest = after_kinds
        .filter(|after| starts_with_a_digest(after))
        .last()?;
    Some(format!("{DIGEST_KIND}{}", &digest[..SHA256_DIGITS]))
}

fn starts_with_a_digest(text: &str) -> bool {
    let hex = text.get(..SHA256_DIGITS);
    hex.is_some_and(|hex| hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

pub(crate) fn parse_assets(
    page: &str,
    origin: &str,
) -> Result<Vec<ReleaseAsset>> {
    if !page.contains("<ul") {
        return Err(Error::Malformed("not a release assets page".into()));
    }
    let after_items = page.split(ITEM).skip(1);
    let items =
        after_items.filter(|item| item.starts_with(|c: char| c == '>' || c.is_whitespace()));
    Ok(items.filter_map(|item| asset_of(item, origin)).collect())
}

fn asset_of(
    item: &str,
    origin: &str,
) -> Option<ReleaseAsset> {
    let (_, after) = item.split_once("href=\"")?;
    let (href, _) = after.split_once('"')?;
    if href.contains("/archive/") {
        return None;
    }
    let browser_download_url = match href.starts_with('/') {
        true => format!("{origin}{href}"),
        false => href.to_string(),
    };
    Some(ReleaseAsset {
        name: percent_decode(href.rsplit('/').next().unwrap_or(href)),
        browser_download_url,
        digest: last_digest(item),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SUM_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const SUM_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const REPO_PATH: &str = "/rabbytesoftware/quiver.desktop";

    #[test]
    fn source_archives_are_not_assets_and_names_are_unescaped() {
        let html = format!(
            "<div><ul><li class=\"Box-row\"><a href=\"{REPO_PATH}/releases/download/t/Quiver%20App.dmg\"><span>x</span></a><span>sha256:{SUM_A}</span></li>\
             <li><a href=\"{REPO_PATH}/archive/refs/tags/t.zip\">Source code (zip)</a></li></ul></div>"
        );

        let assets = parse_assets(&html, "https://github.com").unwrap();

        assert_eq!(assets.len(), 1);
        assert_eq!(assets[0].name, "Quiver App.dmg");
        assert_eq!(
            assets[0].digest.as_deref(),
            Some(format!("sha256:{SUM_A}").as_str())
        );
    }

    #[test]
    fn the_digest_nearest_the_end_of_an_item_is_the_asset_s() {
        let text = format!("sha256:{SUM_A} then sha256:{SUM_B}");
        assert_eq!(
            last_digest(&text).as_deref(),
            Some(format!("sha256:{SUM_B}").as_str())
        );
        assert_eq!(last_digest("sha256:short"), None);
    }

    #[test]
    fn a_stray_percent_sign_is_left_alone() {
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("a%zzb"), "a%zzb");
        assert_eq!(percent_decode("%é"), "%é");
    }
}
