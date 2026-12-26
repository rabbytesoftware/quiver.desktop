use objc2_web_kit::WKDownload;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DownloadId(usize);

impl DownloadId {
    pub(super) fn of(download: &WKDownload) -> Self {
        Self(std::ptr::from_ref(download).addr())
    }
}
