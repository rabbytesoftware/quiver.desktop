use std::future::Future;
use std::io;
use std::sync::Arc;

use futures_util::AsyncReadExt;
use gpui::http_client::{AsyncBody, HttpClient};
use gpui::{App, Asset, AssetSource, Resource};

type Bytes = Arc<[u8]>;

#[derive(Debug)]
pub(crate) enum PictureFile {}

impl Asset for PictureFile {
    type Source = Resource;
    type Output = Option<Bytes>;

    fn load(
        source: Resource,
        cx: &mut App,
    ) -> impl Future<Output = Self::Output> + Send + 'static {
        let (client, embedded) = (cx.http_client(), cx.asset_source().clone());
        async move {
            let read = read(&source, client, embedded).await;
            read.inspect_err(|error| log::warn!("a picture could not be read: {error}"))
                .ok()
        }
    }
}

async fn read(
    source: &Resource,
    client: Arc<dyn HttpClient>,
    embedded: Arc<dyn AssetSource>,
) -> io::Result<Bytes> {
    match source {
        Resource::Path(path) => Ok(std::fs::read(path)?.into()),
        Resource::Uri(uri) => download(uri, client).await,
        Resource::Embedded(path) => {
            let found = embedded.load(path).map_err(io::Error::other)?;
            let bytes = found.ok_or(io::ErrorKind::NotFound)?;
            Ok(bytes.into_owned().into())
        }
    }
}

async fn download(
    uri: &str,
    client: Arc<dyn HttpClient>,
) -> io::Result<Bytes> {
    let asked = client.get(uri, AsyncBody::empty(), true).await;
    let mut response = asked.map_err(io::Error::other)?;
    if !response.status().is_success() {
        return Err(io::Error::other(format!("{uri}: {}", response.status())));
    }
    let mut bytes = Vec::new();
    response.body_mut().read_to_end(&mut bytes).await?;
    Ok(bytes.into())
}
