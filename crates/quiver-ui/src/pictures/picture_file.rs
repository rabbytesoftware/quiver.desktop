use std::future::Future;
use std::io;
use std::sync::Arc;

use futures_util::{AsyncRead, AsyncReadExt};
use gpui::http_client::{AsyncBody, HttpClient};
use gpui::{App, Asset, AssetSource, Resource};

const LARGEST_DOWNLOAD: u64 = 32 * 1024 * 1024;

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
    read_within(response.body_mut(), LARGEST_DOWNLOAD).await
}

async fn read_within(
    body: impl AsyncRead + Unpin,
    largest: u64,
) -> io::Result<Bytes> {
    let mut bytes = Vec::new();
    let read = body.take(largest + 1).read_to_end(&mut bytes).await?;
    if read as u64 > largest {
        let refusal = format!("it is larger than {largest} bytes");
        return Err(io::Error::new(io::ErrorKind::FileTooLarge, refusal));
    }
    Ok(bytes.into())
}

#[cfg(test)]
mod tests {
    use futures_util::io::{repeat, Cursor};
    use gpui::TestAppContext;

    use super::*;

    #[gpui::test]
    async fn a_download_stops_once_it_is_too_large(_: &mut TestAppContext) {
        let whole = read_within(Cursor::new([7; 4]), 4).await.unwrap();
        assert_eq!(*whole, [7; 4]);
        let endless = read_within(repeat(7), 4).await.unwrap_err();
        assert_eq!(endless.kind(), io::ErrorKind::FileTooLarge);
    }
}
