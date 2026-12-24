use crate::domain::DownloadJob;

#[derive(Clone, Copy, Debug)]
pub enum LibraryRead<'a> {
    WithoutQueue,
    Complete(&'a [DownloadJob]),
    Live(&'a [DownloadJob]),
}
