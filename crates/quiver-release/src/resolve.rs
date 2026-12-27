use crate::asset::ResolvedAsset;
use crate::checksum::resolve_checksum;
use crate::http::{client, get_page, latest_tag, page_body};
use crate::page::parse_assets;
use crate::select::select_asset;
use crate::Result;

pub const DEFAULT_REPO: &str = "rabbytesoftware/quiver.desktop";

pub const DEFAULT_ORIGIN: &str = "https://github.com";

pub async fn resolve(
    origin: &str,
    repo: &str,
    tag: Option<&str>,
    os: &str,
    arch: &str,
) -> Result<ResolvedAsset> {
    let http = client()?;
    let tag = match tag {
        Some(tag) => tag.to_string(),
        None => latest_tag(&http, origin, repo).await?,
    };
    let page = get_page(
        &http,
        &format!("{origin}/{repo}/releases/expanded_assets/{tag}"),
    )
    .await?;
    let assets = parse_assets(&page_body(page).await?, origin)?;
    let asset = select_asset(&assets, os, arch)?;
    let checksum = resolve_checksum(&http, asset, &assets).await;

    Ok(ResolvedAsset {
        tag,
        name: asset.name.clone(),
        url: asset.browser_download_url.clone(),
        checksum,
    })
}

pub async fn resolve_own_release(
    tag: Option<&str>,
    platform: &str,
) -> Result<ResolvedAsset> {
    let (os, arch) = platform.split_once('/').unwrap_or((platform, ""));
    resolve(DEFAULT_ORIGIN, DEFAULT_REPO, tag, os, arch).await
}
